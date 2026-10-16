//! The encrypted note store.
//!
//! A random 256-bit vault key encrypts every note with XChaCha20-Poly1305.
//! The key itself is never written in the clear. Each unlock method (the
//! recovery key, Windows Hello) seals its own copy into `vault.json`.
//!
//! Layout under the vault folder:
//! - `vault.json`: format version, sealed key copies, settings, failed-unlock state.
//! - `index.nm`: encrypted list of note ids in tab order, with each note's version.
//! - `notes/<id>.nm`: one encrypted file per note.

use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, Payload};
use chacha20poly1305::{Key, KeyInit, XChaCha20Poly1305, XNonce};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

const FORMAT: u32 = 1;
const MAGIC: &[u8; 4] = b"NMv1";
const NONCE_LEN: usize = 24;

pub type Key32 = Zeroizing<[u8; 32]>;

/// Inactivity lock choices, in seconds. `None` never locks on a timer.
pub const LOCK_STEPS: [(Option<u64>, &str); 10] = [
    (Some(30), "30 seconds"),
    (Some(60), "1 minute"),
    (Some(120), "2 minutes"),
    (Some(300), "5 minutes"),
    (Some(600), "10 minutes"),
    (Some(900), "15 minutes"),
    (Some(1800), "30 minutes"),
    (Some(3600), "1 hour"),
    (Some(14400), "4 hours"),
    (None, "Never"),
];

#[derive(Clone, Copy, Debug)]
pub struct KdfParams {
    pub m_kib: u32,
    pub t: u32,
    pub p: u32,
}

/// Argon2id at 256 MiB and 3 passes. The recovery key already has 256 bits
/// of entropy, so this guards against nothing practical today, but it costs
/// one second per recovery unlock and nothing else.
pub const RECOVERY_KDF: KdfParams = KdfParams {
    m_kib: 256 * 1024,
    t: 3,
    p: 1,
};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Index into `LOCK_STEPS`.
    pub lock_after: usize,
    /// Only consulted when `lock_after` is "Never". Timed settings always
    /// lock on Windows lock and sleep.
    pub lock_on_sleep: bool,
    /// Wipe the vault after this many wrong recovery keys in a row.
    pub wipe_after: Option<u32>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lock_after: 3,
            lock_on_sleep: true,
            wipe_after: None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Failures {
    pub count: u32,
    /// Unix time before which another recovery attempt is refused.
    pub until: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Wrap {
    Recovery {
        salt: String,
        m_kib: u32,
        t: u32,
        p: u32,
        nonce: String,
        sealed: String,
    },
    Hello {
        challenge: String,
        nonce: String,
        sealed: String,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub format: u32,
    pub index_version: u64,
    pub wraps: Vec<Wrap>,
    pub settings: Settings,
    pub failures: Failures,
}

impl Header {
    pub fn hello_challenge(&self) -> Option<[u8; 32]> {
        self.wraps.iter().find_map(|w| match w {
            Wrap::Hello { challenge, .. } => unhex(challenge).ok()?.try_into().ok(),
            _ => None,
        })
    }
}

#[derive(Serialize, Deserialize)]
struct Index {
    version: u64,
    notes: Vec<IndexEntry>,
    active: usize,
}

#[derive(Serialize, Deserialize)]
struct IndexEntry {
    id: String,
    version: u64,
}

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    /// A file is damaged, or was swapped for another.
    Corrupt(String),
    /// The unlock secret didn't open the vault key.
    WrongKey,
    /// The header has no copy of the key for this unlock method.
    NoWrap,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "{e}"),
            Error::Corrupt(what) => write!(f, "{what} is damaged or was replaced"),
            Error::WrongKey => f.write_str("that key doesn't open this vault"),
            Error::NoWrap => f.write_str("this unlock method isn't set up"),
        }
    }
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

pub fn random<const N: usize>() -> [u8; N] {
    let mut out = [0u8; N];
    getrandom::fill(&mut out).expect("the OS random number generator failed");
    out
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Result<Vec<u8>> {
    if s.len() % 2 != 0 {
        return Err(Error::Corrupt("vault.json".into()));
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| Error::Corrupt("vault.json".into())))
        .collect()
}

fn seal(key: &[u8; 32], aad: &[u8], plain: &[u8]) -> ([u8; NONCE_LEN], Vec<u8>) {
    let cipher = XChaCha20Poly1305::new(&Key::from(*key));
    let nonce: [u8; NONCE_LEN] = random();
    let sealed = cipher
        .encrypt(&XNonce::from(nonce), Payload { msg: plain, aad })
        .expect("XChaCha20-Poly1305 encryption has no failure case for in-range input");
    (nonce, sealed)
}

fn open(key: &[u8; 32], nonce: &[u8], aad: &[u8], sealed: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    let nonce: [u8; NONCE_LEN] = nonce.try_into().ok()?;
    let cipher = XChaCha20Poly1305::new(&Key::from(*key));
    cipher
        .decrypt(&XNonce::from(nonce), Payload { msg: sealed, aad })
        .ok()
        .map(Zeroizing::new)
}

/// Stretches the recovery key's entropy into a wrapping key.
pub fn recovery_wrapping_key(entropy: &[u8; 32], salt: &[u8], kdf: KdfParams) -> Key32 {
    let params = Params::new(kdf.m_kib, kdf.t, kdf.p, Some(32)).expect("Argon2 parameters are in range");
    let mut out = Zeroizing::new([0u8; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(entropy, salt, out.as_mut())
        .expect("Argon2 accepts 32-byte input and a 16-byte salt");
    out
}

/// Turns a Windows Hello signature into a wrapping key.
pub fn hello_wrapping_key(signature: &[u8]) -> Key32 {
    Zeroizing::new(Sha256::digest(signature).into())
}

/// Writes through a temporary file and a rename, so a crash leaves either
/// the old file or the new one, never half of each.
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension("tmp");
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

fn write_sealed(path: &Path, key: &[u8; 32], aad: &[u8], plain: &[u8]) -> Result<()> {
    let (nonce, sealed) = seal(key, aad, plain);
    let mut bytes = Vec::with_capacity(4 + NONCE_LEN + sealed.len());
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&nonce);
    bytes.extend_from_slice(&sealed);
    write_atomic(path, &bytes)
}

fn read_sealed(path: &Path, key: &[u8; 32], aad: &[u8], name: &str) -> Result<Zeroizing<Vec<u8>>> {
    let bytes = fs::read(path)?;
    if bytes.len() < 4 + NONCE_LEN || &bytes[..4] != MAGIC {
        return Err(Error::Corrupt(name.into()));
    }
    open(key, &bytes[4..4 + NONCE_LEN], aad, &bytes[4 + NONCE_LEN..]).ok_or_else(|| Error::Corrupt(name.into()))
}

pub fn default_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("NoteMaster")
}

fn header_path(dir: &Path) -> PathBuf {
    dir.join("vault.json")
}

pub fn exists(dir: &Path) -> bool {
    header_path(dir).is_file()
}

pub fn read_header(dir: &Path) -> Result<Header> {
    let text = fs::read_to_string(header_path(dir))?;
    let header: Header = serde_json::from_str(&text).map_err(|_| Error::Corrupt("vault.json".into()))?;
    if header.format != FORMAT {
        return Err(Error::Corrupt("vault.json".into()));
    }
    Ok(header)
}

pub fn write_header(dir: &Path, header: &Header) -> Result<()> {
    let json = serde_json::to_string_pretty(header).expect("the header always serializes");
    write_atomic(&header_path(dir), json.as_bytes())
}

/// Deletes every vault file. Used by the opt-in wipe after failed unlocks.
pub fn wipe(dir: &Path) -> Result<()> {
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    Ok(())
}

pub fn new_note_id() -> String {
    hex(&random::<16>())
}

pub struct Loaded {
    pub notes: Vec<(String, String)>,
    pub active: usize,
    /// Problems worth telling the user about, such as an older copy of a note.
    pub warnings: Vec<String>,
}

pub struct Vault {
    dir: PathBuf,
    pub header: Header,
    key: Key32,
    versions: HashMap<String, u64>,
    /// Notes that failed to decrypt. They stay in the index so a later save
    /// doesn't drop them.
    unreadable: Vec<String>,
}

impl Vault {
    pub fn create(dir: &Path, recovery_entropy: &[u8; 32], kdf: KdfParams) -> Result<Vault> {
        fs::create_dir_all(dir.join("notes"))?;
        let key = Zeroizing::new(random::<32>());
        let salt: [u8; 16] = random();
        let wrapping = recovery_wrapping_key(recovery_entropy, &salt, kdf);
        let (nonce, sealed) = seal(&wrapping, b"wrap:recovery", key.as_ref());
        let header = Header {
            format: FORMAT,
            index_version: 0,
            wraps: vec![Wrap::Recovery {
                salt: hex(&salt),
                m_kib: kdf.m_kib,
                t: kdf.t,
                p: kdf.p,
                nonce: hex(&nonce),
                sealed: hex(&sealed),
            }],
            settings: Settings::default(),
            failures: Failures::default(),
        };
        let mut vault = Vault {
            dir: dir.to_path_buf(),
            header,
            key,
            versions: HashMap::new(),
            unreadable: Vec::new(),
        };
        vault.save_index(&[], 0)?;
        Ok(vault)
    }

    fn with_key(dir: &Path, header: Header, key: &[u8]) -> Result<Vault> {
        let key: [u8; 32] = key.try_into().map_err(|_| Error::Corrupt("vault.json".into()))?;
        Ok(Vault {
            dir: dir.to_path_buf(),
            header,
            key: Zeroizing::new(key),
            versions: HashMap::new(),
            unreadable: Vec::new(),
        })
    }

    pub fn open_with_recovery(dir: &Path, header: Header, entropy: &[u8; 32]) -> Result<Vault> {
        let Some(Wrap::Recovery {
            salt,
            m_kib,
            t,
            p,
            nonce,
            sealed,
        }) = header.wraps.iter().find(|w| matches!(w, Wrap::Recovery { .. }))
        else {
            return Err(Error::NoWrap);
        };
        let kdf = KdfParams {
            m_kib: *m_kib,
            t: *t,
            p: *p,
        };
        let wrapping = recovery_wrapping_key(entropy, &unhex(salt)?, kdf);
        let key = open(&wrapping, &unhex(nonce)?, b"wrap:recovery", &unhex(sealed)?).ok_or(Error::WrongKey)?;
        Self::with_key(dir, header, &key)
    }

    pub fn open_with_hello(dir: &Path, header: Header, wrapping: &[u8; 32]) -> Result<Vault> {
        let Some(Wrap::Hello { nonce, sealed, .. }) = header.wraps.iter().find(|w| matches!(w, Wrap::Hello { .. }))
        else {
            return Err(Error::NoWrap);
        };
        let key = open(wrapping, &unhex(nonce)?, b"wrap:hello", &unhex(sealed)?).ok_or(Error::WrongKey)?;
        Self::with_key(dir, header, &key)
    }

    /// Seals a copy of the vault key for Windows Hello, replacing any older one.
    pub fn set_hello(&mut self, wrapping: &[u8; 32], challenge: &[u8; 32]) -> Result<()> {
        let (nonce, sealed) = seal(wrapping, b"wrap:hello", self.key.as_ref());
        self.header.wraps.retain(|w| !matches!(w, Wrap::Hello { .. }));
        self.header.wraps.push(Wrap::Hello {
            challenge: hex(challenge),
            nonce: hex(&nonce),
            sealed: hex(&sealed),
        });
        write_header(&self.dir, &self.header)
    }

    fn note_path(&self, id: &str) -> PathBuf {
        self.dir.join("notes").join(format!("{id}.nm"))
    }

    pub fn load(&mut self) -> Result<Loaded> {
        let index_bytes = read_sealed(&self.dir.join("index.nm"), &self.key, b"index", "The note list")?;
        let index: Index =
            serde_json::from_slice(&index_bytes).map_err(|_| Error::Corrupt("The note list".into()))?;
        let mut warnings = Vec::new();
        if index.version < self.header.index_version {
            warnings.push("The note list is older than expected. Someone may have restored an old copy.".into());
        }

        let mut notes = Vec::new();
        self.versions.clear();
        self.unreadable.clear();
        for entry in &index.notes {
            let path = self.note_path(&entry.id);
            if !path.exists() {
                // Listed but never written: a tab that was still empty.
                notes.push((entry.id.clone(), String::new()));
                self.versions.insert(entry.id.clone(), entry.version);
                continue;
            }
            let aad = format!("note:{}", entry.id);
            match read_sealed(&path, &self.key, aad.as_bytes(), "A note") {
                Ok(plain) if plain.len() >= 8 => {
                    let version = u64::from_le_bytes(plain[..8].try_into().expect("8 bytes"));
                    if version < entry.version {
                        warnings.push(format!(
                            "A note is older than expected (version {version}, expected {}). Someone may have restored an old copy.",
                            entry.version
                        ));
                    }
                    let text = String::from_utf8_lossy(&plain[8..]).into_owned();
                    self.versions.insert(entry.id.clone(), version.max(entry.version));
                    notes.push((entry.id.clone(), text));
                }
                _ => {
                    warnings.push("A note couldn't be decrypted and is hidden. Its file was left untouched.".into());
                    self.versions.insert(entry.id.clone(), entry.version);
                    self.unreadable.push(entry.id.clone());
                }
            }
        }
        let active = index.active.min(notes.len().saturating_sub(1));
        Ok(Loaded {
            notes,
            active,
            warnings,
        })
    }

    pub fn save_note(&mut self, id: &str, text: &str) -> Result<()> {
        let version = self.versions.get(id).copied().unwrap_or(0) + 1;
        let mut plain = Zeroizing::new(Vec::with_capacity(8 + text.len()));
        plain.extend_from_slice(&version.to_le_bytes());
        plain.extend_from_slice(text.as_bytes());
        let aad = format!("note:{id}");
        write_sealed(&self.note_path(id), &self.key, aad.as_bytes(), &plain)?;
        self.versions.insert(id.to_string(), version);
        Ok(())
    }

    pub fn delete_note(&mut self, id: &str) -> Result<()> {
        self.versions.remove(id);
        match fs::remove_file(self.note_path(id)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }

    /// Records tab order and the active tab, with each note's current version.
    pub fn save_index(&mut self, order: &[String], active: usize) -> Result<()> {
        let version = self.header.index_version + 1;
        let notes = order
            .iter()
            .chain(&self.unreadable)
            .map(|id| IndexEntry {
                id: id.clone(),
                version: self.versions.get(id).copied().unwrap_or(0),
            })
            .collect();
        let index = Index {
            version,
            notes,
            active,
        };
        let json = Zeroizing::new(serde_json::to_vec(&index).expect("the index always serializes"));
        write_sealed(&self.dir.join("index.nm"), &self.key, b"index", &json)?;
        // The header's copy is only a floor for rollback checks, so writing it
        // second is safe: a crash in between leaves the index ahead of it.
        self.header.index_version = version;
        write_header(&self.dir, &self.header)
    }

    pub fn write_header(&self) -> Result<()> {
        write_header(&self.dir, &self.header)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAST: KdfParams = KdfParams { m_kib: 64, t: 1, p: 1 };

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("nm-test-{name}-{}", hex(&random::<6>())));
            TempDir(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn recovery_key_opens_and_wrong_key_fails() {
        let tmp = TempDir::new("recovery");
        let entropy = [7u8; 32];
        Vault::create(&tmp.0, &entropy, FAST).unwrap();
        let header = read_header(&tmp.0).unwrap();
        assert!(Vault::open_with_recovery(&tmp.0, header.clone(), &entropy).is_ok());
        assert!(matches!(Vault::open_with_recovery(&tmp.0, header, &[8u8; 32]), Err(Error::WrongKey)));
    }

    #[test]
    fn hello_and_recovery_unwrap_the_same_key() {
        let tmp = TempDir::new("hello");
        let entropy = [1u8; 32];
        let mut vault = Vault::create(&tmp.0, &entropy, FAST).unwrap();
        let hello = hello_wrapping_key(b"signature bytes");
        vault.set_hello(&hello, &[2u8; 32]).unwrap();
        vault.save_note("a", "secret").unwrap();
        vault.save_index(&["a".into()], 0).unwrap();

        let header = read_header(&tmp.0).unwrap();
        assert_eq!(header.hello_challenge(), Some([2u8; 32]));
        let mut by_hello = Vault::open_with_hello(&tmp.0, header.clone(), &hello).unwrap();
        let mut by_recovery = Vault::open_with_recovery(&tmp.0, header.clone(), &entropy).unwrap();
        assert_eq!(by_hello.load().unwrap().notes, by_recovery.load().unwrap().notes);
        let wrong = hello_wrapping_key(b"other");
        assert!(matches!(Vault::open_with_hello(&tmp.0, header, &wrong), Err(Error::WrongKey)));
    }

    #[test]
    fn set_hello_replaces_the_old_copy() {
        let tmp = TempDir::new("rehello");
        let mut vault = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        vault.set_hello(&[3u8; 32], &[4u8; 32]).unwrap();
        vault.set_hello(&[5u8; 32], &[6u8; 32]).unwrap();
        let header = read_header(&tmp.0).unwrap();
        assert_eq!(header.wraps.len(), 2);
        assert!(Vault::open_with_hello(&tmp.0, header.clone(), &[5u8; 32]).is_ok());
        assert!(Vault::open_with_hello(&tmp.0, header, &[3u8; 32]).is_err());
    }

    #[test]
    fn notes_round_trip_in_order() {
        let tmp = TempDir::new("roundtrip");
        let mut vault = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        vault.save_note("one", "# First\n- [ ] task").unwrap();
        vault.save_note("two", "émoji 😀").unwrap();
        vault.save_index(&["two".into(), "one".into(), "three".into()], 1).unwrap();

        let header = read_header(&tmp.0).unwrap();
        let mut reopened = Vault::open_with_recovery(&tmp.0, header, &[1u8; 32]).unwrap();
        let loaded = reopened.load().unwrap();
        assert_eq!(
            loaded.notes,
            vec![
                ("two".into(), "émoji 😀".into()),
                ("one".into(), "# First\n- [ ] task".into()),
                ("three".into(), String::new()),
            ]
        );
        assert_eq!(loaded.active, 1);
        assert!(loaded.warnings.is_empty());
    }

    #[test]
    fn files_hold_no_plaintext() {
        let tmp = TempDir::new("plaintext");
        let mut vault = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        vault.save_note("n", "correct horse battery staple").unwrap();
        vault.save_index(&["n".into()], 0).unwrap();
        for entry in fs::read_dir(&tmp.0).unwrap().chain(fs::read_dir(tmp.0.join("notes")).unwrap()) {
            let path = entry.unwrap().path();
            if path.is_file() {
                let bytes = fs::read(&path).unwrap();
                assert!(!bytes.windows(5).any(|w| w == b"horse"), "{path:?}");
            }
        }
    }

    #[test]
    fn tampered_or_swapped_notes_are_hidden_not_lost() {
        let tmp = TempDir::new("tamper");
        let mut vault = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        vault.save_note("a", "alpha").unwrap();
        vault.save_note("b", "bravo").unwrap();
        vault.save_index(&["a".into(), "b".into()], 0).unwrap();

        // Copy a's file over b's. The ids differ, so b fails its check.
        fs::copy(tmp.0.join("notes/a.nm"), tmp.0.join("notes/b.nm")).unwrap();
        let header = read_header(&tmp.0).unwrap();
        let mut v = Vault::open_with_recovery(&tmp.0, header, &[1u8; 32]).unwrap();
        let loaded = v.load().unwrap();
        assert_eq!(loaded.notes, vec![("a".into(), "alpha".into())]);
        assert_eq!(loaded.warnings.len(), 1);

        // Saving keeps the unreadable note listed.
        v.save_index(&["a".into()], 0).unwrap();
        let loaded = v.load().unwrap();
        assert_eq!(loaded.warnings.len(), 1);

        // A flipped byte fails too.
        let path = tmp.0.join("notes/a.nm");
        let mut bytes = fs::read(&path).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        fs::write(&path, bytes).unwrap();
        assert_eq!(v.load().unwrap().notes.len(), 0);
    }

    #[test]
    fn rolled_back_note_warns() {
        let tmp = TempDir::new("rollback");
        let mut vault = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        vault.save_note("a", "v1").unwrap();
        let old = fs::read(tmp.0.join("notes/a.nm")).unwrap();
        vault.save_note("a", "v2").unwrap();
        vault.save_index(&["a".into()], 0).unwrap();
        fs::write(tmp.0.join("notes/a.nm"), old).unwrap();
        let loaded = vault.load().unwrap();
        assert_eq!(loaded.notes[0].1, "v1");
        assert_eq!(loaded.warnings.len(), 1);
    }

    #[test]
    fn crash_between_note_and_index_write_keeps_the_newer_note() {
        let tmp = TempDir::new("crash");
        let mut vault = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        vault.save_note("a", "v1").unwrap();
        vault.save_index(&["a".into()], 0).unwrap();
        // The note is written but the index isn't, as after a crash.
        vault.save_note("a", "v2").unwrap();
        let loaded = vault.load().unwrap();
        assert_eq!(loaded.notes[0].1, "v2");
        assert!(loaded.warnings.is_empty());
    }

    #[test]
    fn deleted_note_is_gone() {
        let tmp = TempDir::new("delete");
        let mut vault = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        vault.save_note("a", "x").unwrap();
        vault.delete_note("a").unwrap();
        vault.save_index(&[], 0).unwrap();
        assert!(!tmp.0.join("notes/a.nm").exists());
        assert!(vault.load().unwrap().notes.is_empty());
        vault.delete_note("never-existed").unwrap();
    }

    /// Run with `cargo test --release -- --ignored --nocapture` to see how long
    /// a recovery unlock spends in Argon2.
    #[test]
    #[ignore]
    fn recovery_kdf_timing() {
        let start = std::time::Instant::now();
        recovery_wrapping_key(&[1u8; 32], &[2u8; 16], RECOVERY_KDF);
        let elapsed = start.elapsed();
        println!("Argon2id at {} MiB, {} passes: {elapsed:?}", RECOVERY_KDF.m_kib / 1024, RECOVERY_KDF.t);
        assert!(elapsed.as_secs() < 10);
    }

    #[test]
    fn real_kdf_params_are_valid() {
        assert!(Params::new(RECOVERY_KDF.m_kib, RECOVERY_KDF.t, RECOVERY_KDF.p, Some(32)).is_ok());
    }
}
