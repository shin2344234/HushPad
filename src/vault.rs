//! The encrypted note store.
//!
//! A random 256-bit vault key encrypts every note with XChaCha20-Poly1305.
//! The key itself is never written in the clear. Each unlock method (the
//! recovery key, Windows Hello) seals its own copy into `vault.json`.
//!
//! Layout under the vault folder:
//! - `vault.json`: format version, sealed key copies, settings, failed-unlock state.
//! - `index.nm`: encrypted list of note ids in tab order, with each note's
//!   version, its images, and its password lock if it has one.
//! - `notes/<id>.nm`: one encrypted file per note.
//! - `images/<id>.nm`: one encrypted file per image, sealed with the key of
//!   the note that shows it.
//!
//! A note with its own password gets a random note key that the vault key
//! doesn't wrap. The password wraps one copy. The other copy is sealed to an
//! X25519 escrow key whose private half only the recovery key can open, so
//! a forgotten note password is recoverable from the 24 words.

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
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::Zeroizing;

const FORMAT: u32 = 1;
const MAGIC: &[u8; 4] = b"NMv1";
const NONCE_LEN: usize = 24;
/// Associated data of the Hello wrap. The old one marks a wrap from before the counter seal.
const HELLO_WRAP_AAD: &[u8] = b"wrap:hello:2";
const OLD_HELLO_WRAP_AAD: &[u8] = b"wrap:hello";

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

/// The recovery KDF settings a vault.json may carry: the ones Hushpad writes,
/// and the cheap ones debug builds and tests write. Anything else would reach
/// Argon2 unchecked: zero panics it, huge values run it for days.
fn recovery_kdf(m_kib: u32, t: u32, p: u32) -> Result<KdfParams> {
    let kdf = KdfParams { m_kib, t, p };
    let cheap = cfg!(any(debug_assertions, test)) && (m_kib, t, p) == (64, 1, 1);
    if (m_kib, t, p) == (RECOVERY_KDF.m_kib, RECOVERY_KDF.t, RECOVERY_KDF.p) || cheap {
        Ok(kdf)
    } else {
        Err(Error::Corrupt("vault.json".into()))
    }
}

/// Note passwords can be short, so they get the same Argon2id cost.
pub const NOTE_KDF: KdfParams = RECOVERY_KDF;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Index into `LOCK_STEPS`.
    pub lock_after: usize,
    /// Only consulted when `lock_after` is "Never". Timed settings always
    /// lock on Windows lock and sleep.
    pub lock_on_sleep: bool,
    /// Wipe the vault after this many wrong recovery keys in a row.
    pub wipe_after: Option<u32>,
    /// Keep the window out of screenshots, recordings and screen sharing.
    #[serde(default = "on")]
    pub hide_from_capture: bool,
    /// The global shortcut that shows and hides the window.
    #[serde(default)]
    pub hotkey: Hotkey,
    /// Wrap long lines at the window edge. Off shows a horizontal scrollbar.
    #[serde(default = "on")]
    pub wrap_long_lines: bool,
}

fn on() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lock_after: 3,
            lock_on_sleep: true,
            wipe_after: None,
            hide_from_capture: true,
            hotkey: Hotkey::default(),
            wrap_long_lines: true,
        }
    }
}

/// A global shortcut: RegisterHotKey's MOD_ flags and a virtual key code.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hotkey {
    pub mods: u32,
    pub vk: u32,
}

impl Default for Hotkey {
    /// Ctrl+Alt+D. Ctrl+Alt+Space, the first idea, is often taken.
    fn default() -> Self {
        Self {
            mods: 0x0002 | 0x0001,
            vk: b'D' as u32,
        }
    }
}

/// Choices for wiping after wrong recovery keys. None is off.
pub const WIPE_STEPS: [Option<u32>; 5] = [None, Some(5), Some(10), Some(20), Some(50)];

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

/// The escrow key pair for note passwords. The private half is sealed
/// under the recovery key's wrapping key.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Escrow {
    pub public: String,
    nonce: String,
    sealed: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub format: u32,
    pub index_version: u64,
    pub wraps: Vec<Wrap>,
    pub settings: Settings,
    pub failures: Failures,
    /// Missing from vaults made before note passwords existed. The next
    /// recovery unlock adds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub escrow: Option<Escrow>,
    /// A tag over the format, `index_version`, settings and escrow public key,
    /// keyed from the vault key. Missing from 1.0.0 candidate vaults, which
    /// get it at their first unlock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    auth: Option<Sealed>,
    /// The recovery failure counter sealed under a key from the Hello copy
    /// (D-030). When it exists, `failures` stays zero.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    counter: Option<Sealed>,
}

/// A nonce and the bytes sealed with it, as hex.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Sealed {
    nonce: String,
    sealed: String,
}

/// The header fields that `Header::auth` covers.
#[derive(Serialize)]
struct Authed<'a> {
    format: u32,
    index_version: u64,
    settings: &'a Settings,
    escrow_public: Option<&'a str>,
}

fn authed_bytes(h: &Header) -> Vec<u8> {
    let part = Authed {
        format: h.format,
        index_version: h.index_version,
        settings: &h.settings,
        escrow_public: h.escrow.as_ref().map(|e| e.public.as_str()),
    };
    serde_json::to_vec(&part).expect("the authenticated header part always serializes")
}

fn derived_key(label: &[u8], from: &[u8; 32]) -> Key32 {
    let mut h = Sha256::new();
    h.update(label);
    h.update(from);
    Zeroizing::new(h.finalize().into())
}

fn header_tag(vault_key: &[u8; 32], h: &Header) -> Sealed {
    let key = derived_key(b"hushpad header auth", vault_key);
    let (nonce, tag) = seal(&key, &authed_bytes(h), b"");
    Sealed {
        nonce: hex(&nonce),
        sealed: hex(&tag),
    }
}

fn header_tag_holds(vault_key: &[u8; 32], h: &Header, tag: &Sealed) -> bool {
    let key = derived_key(b"hushpad header auth", vault_key);
    match (unhex(&tag.nonce), unhex(&tag.sealed)) {
        (Ok(nonce), Ok(sealed)) => open(&key, &nonce, &authed_bytes(h), &sealed).is_some(),
        _ => false,
    }
}

/// The key that seals the recovery failure counter, from the Hello wrapping key.
fn counter_key(hello_wrapping: &[u8; 32]) -> Key32 {
    derived_key(b"hushpad failure counter", hello_wrapping)
}

fn seal_counter(key: &[u8; 32], failures: &Failures) -> Sealed {
    let json = serde_json::to_vec(failures).expect("the counter always serializes");
    let (nonce, sealed) = seal(key, b"counter", &json);
    Sealed {
        nonce: hex(&nonce),
        sealed: hex(&sealed),
    }
}

fn open_counter(key: &[u8; 32], sealed: &Sealed) -> Option<Failures> {
    let plain = open(key, &unhex(&sealed.nonce).ok()?, b"counter", &unhex(&sealed.sealed).ok()?)?;
    serde_json::from_slice(&plain).ok()
}

/// How a password-protected note's key is stored.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct NoteLock {
    salt: String,
    m_kib: u32,
    t: u32,
    p: u32,
    nonce: String,
    sealed: String,
    /// The note key sealed to the escrow key: an ephemeral X25519 public
    /// key, and the key copy sealed with the shared secret.
    escrow_public: String,
    escrow_nonce: String,
    escrow_sealed: String,
    #[serde(default)]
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    shelves: Vec<Shelf>,
    /// Notes put away in the library. They are never also in `notes`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    library: Vec<LibraryRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_shelf: Option<String>,
    /// Set once the header carries its tag. A header without one next to an
    /// index with this set was stripped, not written by an old Hushpad.
    #[serde(default)]
    authed: bool,
}

/// A library note as stored: its listing plus what a tab note's index entry holds.
#[derive(Serialize, Deserialize)]
struct LibraryRecord {
    #[serde(flatten)]
    entry: LibraryEntry,
    version: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    images: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    lock: Option<NoteLock>,
}

/// A folder in the library. `parent` is None for a shelf at the top.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shelf {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
}

/// Where a note sits in the library. `shelf` None means the top.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Placement {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shelf: Option<String>,
}

/// A put-away note, as the library panel lists it. `date` is Unix seconds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LibraryEntry {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shelf: Option<String>,
    pub date: u64,
}

/// Everything the library part of the index holds, copied to undo a failed write.
#[derive(Clone)]
struct LibraryState {
    order: Vec<String>,
    active: usize,
    shelves: Vec<Shelf>,
    library: Vec<LibraryEntry>,
    last_shelf: Option<String>,
    was: HashMap<String, Placement>,
}

#[derive(Serialize, Deserialize)]
struct IndexEntry {
    id: String,
    version: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    images: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    lock: Option<NoteLock>,
    /// Name and shelf this note had in the library before it was opened.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    was: Option<Placement>,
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
    /// The note has a password and hasn't been opened.
    Locked,
    /// The vault predates note passwords and needs one recovery unlock.
    NoEscrow,
    /// vault.json doesn't match its tag, or its escrow key doesn't match the escrow secret.
    Tampered,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "{e}"),
            Error::Corrupt(what) => write!(f, "{what} is damaged or was replaced"),
            Error::WrongKey => f.write_str("that key doesn't open this vault"),
            Error::NoWrap => f.write_str("this unlock method isn't set up"),
            Error::Locked => f.write_str("the note is locked"),
            Error::NoEscrow => f.write_str("note passwords aren't set up for this vault yet"),
            Error::Tampered => f.write_str(
                "vault.json was changed outside Hushpad, so the vault won't open. Someone may have written to the vault folder",
            ),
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
    // is_ascii_hexdigit also keeps the byte slices below on char boundaries.
    if !s.len().is_multiple_of(2) || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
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

fn password_key(password: &str, salt: &[u8], kdf: KdfParams) -> Key32 {
    let params = Params::new(kdf.m_kib, kdf.t, kdf.p, Some(32)).expect("Argon2 parameters are in range");
    let mut out = Zeroizing::new([0u8; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(password.as_bytes(), salt, out.as_mut())
        .expect("Argon2 accepts any password and a 16-byte salt");
    out
}

fn new_escrow(wrapping: &[u8; 32]) -> Escrow {
    let secret = StaticSecret::from(random::<32>());
    let public = PublicKey::from(&secret);
    let (nonce, sealed) = seal(wrapping, b"escrow", secret.as_bytes());
    Escrow {
        public: hex(public.as_bytes()),
        nonce: hex(&nonce),
        sealed: hex(&sealed),
    }
}

/// The key that seals a note key copy for escrow, from an X25519 exchange.
fn escrow_key(shared: &[u8; 32], ephemeral: &[u8; 32], recipient: &[u8; 32]) -> Key32 {
    let mut h = Sha256::new();
    h.update(b"note-master escrow");
    h.update(shared);
    h.update(ephemeral);
    h.update(recipient);
    Zeroizing::new(h.finalize().into())
}

fn hex32(s: &str) -> Result<[u8; 32]> {
    unhex(s)?.try_into().map_err(|_| Error::Corrupt("The note list".into()))
}

/// Wraps a fresh note key with `password` and seals a second copy to the
/// escrow key. Takes about a second for Argon2, so run it off the UI thread.
pub fn new_note_lock(escrow_public: &[u8; 32], id: &str, password: &str) -> (Key32, NoteLock) {
    new_note_lock_with(escrow_public, id, password, NOTE_KDF)
}

/// A note lock with cheap Argon2 settings, for the debug sample notes.
#[cfg(debug_assertions)]
pub fn sample_note_lock(escrow_public: &[u8; 32], id: &str, password: &str) -> (Key32, NoteLock) {
    new_note_lock_with(escrow_public, id, password, KdfParams { m_kib: 64, t: 1, p: 1 })
}

fn new_note_lock_with(escrow_public: &[u8; 32], id: &str, password: &str, kdf: KdfParams) -> (Key32, NoteLock) {
    let key = Zeroizing::new(random::<32>());
    let salt: [u8; 16] = random();
    let wrapping = password_key(password, &salt, kdf);
    let (nonce, sealed) = seal(&wrapping, format!("notekey:{id}").as_bytes(), key.as_ref());

    let ephemeral = StaticSecret::from(random::<32>());
    let eph_public = PublicKey::from(&ephemeral);
    let shared = Zeroizing::new(ephemeral.diffie_hellman(&PublicKey::from(*escrow_public)).to_bytes());
    let escrow = escrow_key(&shared, eph_public.as_bytes(), escrow_public);
    let (escrow_nonce, escrow_sealed) = seal(&escrow, format!("noteescrow:{id}").as_bytes(), key.as_ref());
    let lock = NoteLock {
        salt: hex(&salt),
        m_kib: kdf.m_kib,
        t: kdf.t,
        p: kdf.p,
        nonce: hex(&nonce),
        sealed: hex(&sealed),
        escrow_public: hex(eph_public.as_bytes()),
        escrow_nonce: hex(&escrow_nonce),
        escrow_sealed: hex(&escrow_sealed),
        failures: Failures::default(),
    };
    (key, lock)
}

fn note_key_from(bytes: Zeroizing<Vec<u8>>) -> Result<Key32> {
    let key: [u8; 32] = bytes.as_slice().try_into().map_err(|_| Error::Corrupt("The note list".into()))?;
    Ok(Zeroizing::new(key))
}

/// Opens a note key with its password. Runs Argon2, so keep it off the UI thread.
pub fn note_key_from_password(lock: &NoteLock, id: &str, password: &str) -> Result<Key32> {
    let kdf = KdfParams {
        m_kib: lock.m_kib,
        t: lock.t,
        p: lock.p,
    };
    let wrapping = password_key(password, &unhex(&lock.salt)?, kdf);
    let key = open(&wrapping, &unhex(&lock.nonce)?, format!("notekey:{id}").as_bytes(), &unhex(&lock.sealed)?)
        .ok_or(Error::WrongKey)?;
    note_key_from(key)
}

/// Opens a note key with the recovery key, through the escrow copy. Runs
/// Argon2, so keep it off the UI thread.
pub fn note_key_from_recovery(header: &Header, lock: &NoteLock, id: &str, entropy: &[u8; 32]) -> Result<Key32> {
    let Some(Wrap::Recovery { salt, m_kib, t, p, .. }) = header.wraps.iter().find(|w| matches!(w, Wrap::Recovery { .. }))
    else {
        return Err(Error::NoWrap);
    };
    let escrow = header.escrow.as_ref().ok_or(Error::NoEscrow)?;
    let kdf = recovery_kdf(*m_kib, *t, *p)?;
    let wrapping = recovery_wrapping_key(entropy, &unhex(salt)?, kdf);
    let secret = open(&wrapping, &unhex(&escrow.nonce)?, b"escrow", &unhex(&escrow.sealed)?).ok_or(Error::WrongKey)?;
    let secret: [u8; 32] = secret.as_slice().try_into().map_err(|_| Error::Corrupt("vault.json".into()))?;
    let secret = StaticSecret::from(secret);
    // The stored public key must belong to the secret the recovery key opened.
    let public = *PublicKey::from(&secret).as_bytes();
    if hex32(&escrow.public)? != public {
        return Err(Error::Tampered);
    }
    let ephemeral = hex32(&lock.escrow_public)?;
    let shared = Zeroizing::new(secret.diffie_hellman(&PublicKey::from(ephemeral)).to_bytes());
    let key = escrow_key(&shared, &ephemeral, &public);
    let aad = format!("noteescrow:{id}");
    let note_key =
        open(&key, &unhex(&lock.escrow_nonce)?, aad.as_bytes(), &unhex(&lock.escrow_sealed)?).ok_or(Error::WrongKey)?;
    note_key_from(note_key)
}

/// Image ids a note's markdown refers to, as `![...](nm:<id>)`.
pub fn image_refs(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (i, _) in text.match_indices("](nm:") {
        let id: String = text[i + 5..].chars().take_while(char::is_ascii_hexdigit).collect();
        if is_id(&id) && !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

/// Note and image ids are 32 lowercase hex characters. Checking keeps a
/// crafted link from naming a path outside the vault.
pub fn is_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Reads one note's images. Holds a copy of the note's key, so it's dropped
/// (and the key zeroed) along with the editor that owns it.
pub struct ImageSource {
    dir: PathBuf,
    /// The note's key, then the vault key for a protected note. A crash
    /// partway through adding or removing a password can leave images
    /// sealed with either.
    keys: Vec<Key32>,
}

impl ImageSource {
    pub fn load(&self, id: &str) -> Option<Zeroizing<Vec<u8>>> {
        if !is_id(id) {
            return None;
        }
        let path = self.dir.join(format!("{id}.nm"));
        let aad = format!("image:{id}");
        self.keys.iter().find_map(|k| read_sealed(&path, k, aad.as_bytes(), "An image").ok())
    }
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

/// Debug builds keep their own vault and Windows Hello key, so running one
/// never touches the notes or the Hello key of the installed copy.
pub fn default_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let (name, old_name) = if cfg!(debug_assertions) {
        ("Hushpad.Debug", "NoteMaster.Debug")
    } else {
        ("Hushpad", "NoteMaster")
    };
    move_old_dir(&base.join(old_name), &base.join(name))
}

/// Moves a vault folder from before the rename to Hushpad into place, and
/// returns the folder to use. If the move fails, the vault stays where it was.
fn move_old_dir(old: &Path, new: &Path) -> PathBuf {
    if !new.exists() && old.exists() && std::fs::rename(old, new).is_err() {
        return old.to_path_buf();
    }
    new.to_path_buf()
}

fn header_path(dir: &Path) -> PathBuf {
    dir.join("vault.json")
}

pub fn exists(dir: &Path) -> bool {
    header_path(dir).is_file()
}

fn backup_path(dir: &Path) -> PathBuf {
    dir.join("vault.json.bak")
}

/// True when vault.json is gone but the folder still holds notes: the folder
/// is damaged, and setup there would orphan them (SR-12).
pub fn damaged(dir: &Path) -> bool {
    if exists(dir) {
        return false;
    }
    dir.join("index.nm").exists()
        || fs::read_dir(dir.join("notes")).is_ok_and(|mut entries| entries.next().is_some())
}

/// Puts the copy of vault.json kept after the last unlock back in place, when
/// vault.json is missing. Returns whether the vault folder has a vault.json now.
pub fn restore_backup(dir: &Path) -> bool {
    if exists(dir) {
        return true;
    }
    // Only a copy that parses as a header is put back.
    let Ok(text) = fs::read_to_string(backup_path(dir)) else {
        return false;
    };
    match serde_json::from_str::<Header>(&text) {
        Ok(h) if h.format == FORMAT => write_atomic(&header_path(dir), text.as_bytes()).is_ok(),
        _ => false,
    }
}

fn write_backup(dir: &Path, header: &Header) {
    let json = serde_json::to_string_pretty(header).expect("the header always serializes");
    let _ = write_atomic(&backup_path(dir), json.as_bytes());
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

/// What a wrong recovery key did to the vault.
#[derive(Debug, PartialEq, Eq)]
pub enum RecoveryFailure {
    /// Wait this many seconds before the next try: 1, 2, 4 and so on up to 5 minutes.
    Wait(u64),
    /// The erase-after-N limit was reached and every vault file is gone.
    Erased,
    /// Hello can't check the counter (D-031): this many wrong keys are left
    /// before the vault is erased.
    TriesLeft(u32),
}

/// Wrong recovery keys allowed when Windows Hello can't check the counter (D-031).
pub const TRIES_WITHOUT_HELLO: u32 = 3;

/// What `recover` did.
pub enum Recovery {
    Opened(Box<Vault>),
    /// A valid recovery key that doesn't open this vault.
    Wrong(RecoveryFailure),
    /// A recent wrong key still holds recovery off for this many seconds.
    Wait(u64),
    Failed(Error),
}

/// How the recovery failure counter is kept for this attempt.
enum Counter {
    /// Sealed under the Hello copy (D-030).
    Sealed(Failures, Key32),
    /// A vault from a 1.0.0 candidate whose Hello copy predates the seal.
    Plain,
    /// Hello can't be used, so the counter can't be read (D-031).
    NoHello,
}

fn counter_mode(header: &Header, hello_wrapping: Option<&[u8; 32]>) -> Result<Counter> {
    let (Some(wrapping), Some(Wrap::Hello { nonce, sealed, .. })) =
        (hello_wrapping, header.wraps.iter().find(|w| matches!(w, Wrap::Hello { .. })))
    else {
        return Ok(Counter::NoHello);
    };
    let (nonce, sealed) = (unhex(nonce)?, unhex(sealed)?);
    if open(wrapping, &nonce, HELLO_WRAP_AAD, &sealed).is_some() {
        let key = counter_key(wrapping);
        let failures = header.counter.as_ref().and_then(|c| open_counter(&key, c)).ok_or(Error::Tampered)?;
        Ok(Counter::Sealed(failures, key))
    } else if open(wrapping, &nonce, OLD_HELLO_WRAP_AAD, &sealed).is_some() {
        Ok(Counter::Plain)
    } else {
        // Hello's key no longer matches this vault.
        Ok(Counter::NoHello)
    }
}

/// Longest wait between recovery attempts, in seconds.
const MAX_WAIT: u64 = 300;

fn backoff(count: u32, now: u64) -> (u64, u64) {
    let delay = (1u64 << (count - 1).min(9)).min(MAX_WAIT);
    (delay, now + delay)
}

/// Opens the vault with the recovery key and keeps the failure counter.
/// `hello_wrapping` is the key from Windows Hello's prompt, or None when
/// Hello can't be used. Runs Argon2, so keep it off the UI thread.
pub fn recover(dir: &Path, entropy: &[u8; 32], hello_wrapping: Option<&[u8; 32]>, now: u64) -> Recovery {
    let header = match read_header(dir) {
        Ok(h) => h,
        Err(e) => return Recovery::Failed(e),
    };
    let counter = match counter_mode(&header, hello_wrapping) {
        Ok(c) => c,
        Err(e) => return Recovery::Failed(e),
    };
    let until = match &counter {
        Counter::Sealed(f, _) => f.until,
        Counter::Plain => header.failures.until,
        Counter::NoHello => 0,
    };
    // A hand-edited deadline must not lock recovery out for good.
    let until = until.min(now.saturating_add(MAX_WAIT));
    if until > now {
        return Recovery::Wait(until - now);
    }
    match Vault::open_with_recovery(dir, header.clone(), entropy) {
        Ok(mut vault) => {
            vault.header.failures = Failures::default();
            if let Counter::Sealed(_, key) = &counter {
                vault.header.counter = Some(seal_counter(key, &Failures::default()));
            }
            match vault.write_header() {
                Ok(()) => Recovery::Opened(Box::new(vault)),
                Err(e) => Recovery::Failed(e),
            }
        }
        Err(Error::WrongKey) => match failed_attempt(dir, header, counter, now) {
            Ok(outcome) => Recovery::Wrong(outcome),
            Err(e) => Recovery::Failed(e),
        },
        Err(e) => Recovery::Failed(e),
    }
}

/// Counts a wrong recovery key, then writes the new count or, when a limit
/// is reached, wipes the vault.
fn failed_attempt(dir: &Path, mut header: Header, counter: Counter, now: u64) -> Result<RecoveryFailure> {
    let outcome = match counter {
        Counter::Sealed(mut f, key) => {
            f.count += 1;
            let (delay, until) = backoff(f.count, now);
            f.until = until;
            if header.settings.wipe_after.is_some_and(|limit| f.count >= limit) {
                wipe(dir)?;
                return Ok(RecoveryFailure::Erased);
            }
            header.counter = Some(seal_counter(&key, &f));
            RecoveryFailure::Wait(delay)
        }
        Counter::Plain => {
            header.failures.count += 1;
            let (delay, until) = backoff(header.failures.count, now);
            header.failures.until = until;
            if header.settings.wipe_after.is_some_and(|limit| header.failures.count >= limit) {
                wipe(dir)?;
                return Ok(RecoveryFailure::Erased);
            }
            RecoveryFailure::Wait(delay)
        }
        Counter::NoHello => {
            header.failures.count += 1;
            if header.failures.count >= TRIES_WITHOUT_HELLO {
                wipe(dir)?;
                return Ok(RecoveryFailure::Erased);
            }
            RecoveryFailure::TriesLeft(TRIES_WITHOUT_HELLO - header.failures.count)
        }
    };
    write_header(dir, &header)?;
    Ok(outcome)
}

pub fn new_note_id() -> String {
    hex(&random::<16>())
}

pub struct Loaded {
    /// Each note's id and text. Password-protected notes have no text until opened.
    pub notes: Vec<(String, Option<String>)>,
    pub active: usize,
    /// Problems worth telling the user about, such as an older copy of a note.
    pub warnings: Vec<String>,
}

/// The highest note list version seen, kept outside the vault folder so a
/// restore of the whole folder shows up (SR-8, D-033). Nothing is stored when
/// no store is set, as in unit tests.
pub trait FloorStore: Send {
    fn get(&self, id: &str) -> Option<u64>;
    fn set(&self, id: &str, version: u64);
}

pub struct Vault {
    dir: PathBuf,
    floor: Option<Box<dyn FloorStore>>,
    pub header: Header,
    /// The escrow public key as it was when the header's tag checked out.
    escrow_pub: Option<[u8; 32]>,
    /// The header has no tag yet. `load` adds it.
    legacy: bool,
    key: Key32,
    versions: HashMap<String, u64>,
    /// Notes that failed to decrypt. They stay in the index so a later save
    /// doesn't drop them.
    unreadable: Vec<String>,
    /// Image ids each note refers to, kept in the index for orphan cleanup.
    images: HashMap<String, Vec<String>>,
    locks: HashMap<String, NoteLock>,
    /// Keys of password-protected notes opened in this session.
    note_keys: HashMap<String, Key32>,
    /// Tab order and active tab as of the last index save.
    order: Vec<String>,
    active: usize,
    shelves: Vec<Shelf>,
    library: Vec<LibraryEntry>,
    last_shelf: Option<String>,
    /// Library name and shelf of tab notes that came out of the library.
    was: HashMap<String, Placement>,
}

impl Vault {
    pub fn create(dir: &Path, recovery_entropy: &[u8; 32], kdf: KdfParams) -> Result<Vault> {
        // A folder that already has a note list belongs to a vault whose key
        // this call can't know. Writing a new one would orphan its notes.
        if dir.join("index.nm").exists() {
            return Err(Error::Corrupt("The vault folder".into()));
        }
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
            escrow: Some(new_escrow(&wrapping)),
            auth: None,
            counter: None,
        };
        let mut vault = Self::with_key(dir, header, key.as_ref())?;
        // A new vault has its tag from the first write.
        vault.legacy = false;
        vault.save_index(&[], 0)?;
        Ok(vault)
    }

    /// Checks the header's tag under the vault key. A header without one is
    /// from a 1.0.0 candidate: `load` takes it as it is, once, and tags it.
    fn with_key(dir: &Path, header: Header, key: &[u8]) -> Result<Vault> {
        let key: [u8; 32] = key.try_into().map_err(|_| Error::Corrupt("vault.json".into()))?;
        let legacy = match &header.auth {
            Some(tag) if header_tag_holds(&key, &header, tag) => false,
            Some(_) => return Err(Error::Tampered),
            None => true,
        };
        // The tag held, so this header is the vault's own: keep a second copy.
        if !legacy {
            write_backup(dir, &header);
        }
        Ok(Vault {
            dir: dir.to_path_buf(),
            escrow_pub: header.escrow.as_ref().and_then(|e| hex32(&e.public).ok()),
            floor: None,
            legacy,
            header,
            key: Zeroizing::new(key),
            versions: HashMap::new(),
            unreadable: Vec::new(),
            images: HashMap::new(),
            locks: HashMap::new(),
            note_keys: HashMap::new(),
            order: Vec::new(),
            active: 0,
            shelves: Vec::new(),
            library: Vec::new(),
            last_shelf: None,
            was: HashMap::new(),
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
        let kdf = recovery_kdf(*m_kib, *t, *p)?;
        let wrapping = recovery_wrapping_key(entropy, &unhex(salt)?, kdf);
        let key = open(&wrapping, &unhex(nonce)?, b"wrap:recovery", &unhex(sealed)?).ok_or(Error::WrongKey)?;
        let mut vault = Self::with_key(dir, header, &key)?;
        if vault.header.escrow.is_none() {
            let escrow = new_escrow(&wrapping);
            vault.escrow_pub = hex32(&escrow.public).ok();
            vault.header.escrow = Some(escrow);
            vault.write_header()?;
        }
        Ok(vault)
    }

    pub fn open_with_hello(dir: &Path, header: Header, wrapping: &[u8; 32]) -> Result<Vault> {
        let Some(Wrap::Hello { nonce, sealed, .. }) = header.wraps.iter().find(|w| matches!(w, Wrap::Hello { .. }))
        else {
            return Err(Error::NoWrap);
        };
        let (nonce, sealed) = (unhex(nonce)?, unhex(sealed)?);
        let (key, old_wrap) = match open(wrapping, &nonce, HELLO_WRAP_AAD, &sealed) {
            Some(key) => (key, false),
            None => match open(wrapping, &nonce, OLD_HELLO_WRAP_AAD, &sealed) {
                Some(key) => (key, true),
                // A counter that opens under this Hello key proves the key is the
                // right one, so a wrap that still won't open was edited (SR-14).
                // Without that proof the Hello key changed, such as after a PIN reset.
                None if header.counter.as_ref().is_some_and(|c| open_counter(&counter_key(wrapping), c).is_some()) => {
                    return Err(Error::Tampered);
                }
                None => return Err(Error::WrongKey),
            },
        };
        let mut vault = Self::with_key(dir, header, &key)?;
        if old_wrap {
            // First Hello unlock of a 1.0.0 candidate vault: seal the counter it
            // kept in the clear, and mark the wrap so the seal can't be dropped.
            let failures = std::mem::take(&mut vault.header.failures);
            let challenge = vault.header.hello_challenge().ok_or(Error::NoWrap)?;
            vault.set_hello_with(wrapping, &challenge, &failures)?;
        }
        Ok(vault)
    }

    /// Seals a copy of the vault key for Windows Hello, replacing any older
    /// one, and starts the sealed recovery failure counter at zero.
    pub fn set_hello(&mut self, wrapping: &[u8; 32], challenge: &[u8; 32]) -> Result<()> {
        self.set_hello_with(wrapping, challenge, &Failures::default())
    }

    fn set_hello_with(&mut self, wrapping: &[u8; 32], challenge: &[u8; 32], failures: &Failures) -> Result<()> {
        let (nonce, sealed) = seal(wrapping, HELLO_WRAP_AAD, self.key.as_ref());
        self.header.wraps.retain(|w| !matches!(w, Wrap::Hello { .. }));
        self.header.wraps.push(Wrap::Hello {
            challenge: hex(challenge),
            nonce: hex(&nonce),
            sealed: hex(&sealed),
        });
        self.header.failures = Failures::default();
        self.header.counter = Some(seal_counter(&counter_key(wrapping), failures));
        self.write_header()
    }

    fn note_path(&self, id: &str) -> PathBuf {
        self.dir.join("notes").join(format!("{id}.nm"))
    }

    fn images_dir(&self) -> PathBuf {
        self.dir.join("images")
    }

    fn image_path(&self, id: &str) -> PathBuf {
        self.images_dir().join(format!("{id}.nm"))
    }

    /// The key a note is sealed with, if it's available.
    fn key_for(&self, id: &str) -> Option<&[u8; 32]> {
        if self.locks.contains_key(id) {
            self.note_keys.get(id).map(|k| &**k)
        } else {
            Some(&self.key)
        }
    }

    pub fn load(&mut self) -> Result<Loaded> {
        let index_bytes = read_sealed(&self.dir.join("index.nm"), &self.key, b"index", "The note list")?;
        let index: Index =
            serde_json::from_slice(&index_bytes).map_err(|_| Error::Corrupt("The note list".into()))?;
        let mut warnings = Vec::new();
        let migrate = self.legacy;
        if migrate {
            // No tag, and an index that says it had one: the tag was stripped.
            if index.authed {
                return Err(Error::Tampered);
            }
            // The header goes first. A crash before the index follows leaves
            // a tagged header, which is checked as one.
            self.legacy = false;
            self.write_header()?;
        }
        let seen = self.floor_get();
        if index.version < self.header.index_version {
            warnings.push("The note list is older than expected. Someone may have restored an old copy.".into());
        } else if seen.is_some_and(|seen| index.version < seen) {
            warnings.push("This vault folder is older than the last one opened on this PC. Someone may have restored an old backup of the whole folder.".into());
        }
        // After a warning the older copy becomes the new floor, so it shows once.
        self.floor_set(index.version);

        let mut notes = Vec::new();
        self.versions.clear();
        self.unreadable.clear();
        self.images.clear();
        self.locks.clear();
        self.note_keys.clear();
        self.order.clear();
        self.shelves = index.shelves;
        self.library.clear();
        self.last_shelf = index.last_shelf;
        self.was.clear();
        // Library notes stay sealed until opened, so only their metadata loads.
        for record in index.library {
            let id = record.entry.id.clone();
            self.versions.insert(id.clone(), record.version);
            self.images.insert(id.clone(), record.images);
            if let Some(lock) = record.lock {
                self.locks.insert(id, lock);
            }
            self.library.push(record.entry);
        }
        for entry in index.notes {
            let id = entry.id;
            if let Some(was) = entry.was {
                self.was.insert(id.clone(), was);
            }
            self.versions.insert(id.clone(), entry.version);
            if let Some(lock) = entry.lock {
                // Its text stays sealed until someone enters the password.
                self.locks.insert(id.clone(), lock);
                self.images.insert(id.clone(), entry.images);
                self.order.push(id.clone());
                notes.push((id, None));
                continue;
            }
            if !self.note_path(&id).exists() {
                // Listed but never written: a tab that was still empty.
                self.order.push(id.clone());
                notes.push((id, Some(String::new())));
                continue;
            }
            match self.read_note(&id, &self.key) {
                Ok((version, text)) => {
                    if version < entry.version {
                        warnings.push(format!(
                            "A note is older than expected (version {version}, expected {}). Someone may have restored an old copy.",
                            entry.version
                        ));
                    }
                    self.versions.insert(id.clone(), version.max(entry.version));
                    self.images.insert(id.clone(), image_refs(&text));
                    self.order.push(id.clone());
                    notes.push((id, Some(text)));
                }
                Err(_) => {
                    warnings.push("A note couldn't be decrypted and is hidden. Its file was left untouched.".into());
                    self.images.insert(id.clone(), entry.images);
                    self.unreadable.push(id);
                }
            }
        }
        self.remove_orphan_images();
        let active = index.active.min(notes.len().saturating_sub(1));
        self.active = active;
        if migrate {
            // Marks the index, so the tag can't be stripped again.
            self.write_index()?;
        }
        Ok(Loaded {
            notes,
            active,
            warnings,
        })
    }

    /// Decrypts a note file into its version number and text.
    fn read_note(&self, id: &str, key: &[u8; 32]) -> Result<(u64, String)> {
        let aad = format!("note:{id}");
        let plain = read_sealed(&self.note_path(id), key, aad.as_bytes(), "A note")?;
        if plain.len() < 8 {
            return Err(Error::Corrupt("A note".into()));
        }
        let version = u64::from_le_bytes(plain[..8].try_into().expect("8 bytes"));
        Ok((version, String::from_utf8_lossy(&plain[8..]).into_owned()))
    }

    /// Deletes image files no note refers to: images whose markdown was
    /// deleted, or pasted into a note that never got saved.
    fn remove_orphan_images(&self) {
        let Ok(entries) = fs::read_dir(self.images_dir()) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let id = name.strip_suffix(".nm").unwrap_or("");
            let used = self.images.values().any(|ids| ids.iter().any(|i| i == id));
            if !used {
                let _ = fs::remove_file(&path);
            }
        }
    }

    pub fn save_note(&mut self, id: &str, text: &str) -> Result<()> {
        let key = Zeroizing::new(*self.key_for(id).ok_or(Error::Locked)?);
        self.write_note(id, text, &key)
    }

    fn write_note(&mut self, id: &str, text: &str, key: &[u8; 32]) -> Result<()> {
        let version = self.versions.get(id).copied().unwrap_or(0) + 1;
        let mut plain = Zeroizing::new(Vec::with_capacity(8 + text.len()));
        plain.extend_from_slice(&version.to_le_bytes());
        plain.extend_from_slice(text.as_bytes());
        let aad = format!("note:{id}");
        write_sealed(&self.note_path(id), key, aad.as_bytes(), &plain)?;
        self.versions.insert(id.to_string(), version);
        self.images.insert(id.to_string(), image_refs(text));
        Ok(())
    }

    /// Deletes a note and the images only it used.
    pub fn delete_note(&mut self, id: &str) -> Result<()> {
        self.versions.remove(id);
        self.locks.remove(id);
        self.note_keys.remove(id);
        self.library.retain(|e| e.id != id);
        self.was.remove(id);
        let mine = self.images.remove(id).unwrap_or_default();
        for image in mine {
            if !self.images.values().any(|ids| ids.contains(&image)) {
                let _ = fs::remove_file(self.image_path(&image));
            }
        }
        match fs::remove_file(self.note_path(id)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }

    /// Records tab order and the active tab, with each note's current version.
    pub fn save_index(&mut self, order: &[String], active: usize) -> Result<()> {
        self.order = order.to_vec();
        self.active = active;
        self.write_index()
    }

    fn write_index(&mut self) -> Result<()> {
        let version = self.header.index_version + 1;
        let notes = self
            .order
            .iter()
            .chain(&self.unreadable)
            .map(|id| IndexEntry {
                id: id.clone(),
                version: self.versions.get(id).copied().unwrap_or(0),
                images: self.images.get(id).cloned().unwrap_or_default(),
                lock: self.locks.get(id).cloned(),
                was: self.was.get(id).cloned(),
            })
            .collect();
        let library = self
            .library
            .iter()
            .map(|entry| LibraryRecord {
                entry: entry.clone(),
                version: self.versions.get(&entry.id).copied().unwrap_or(0),
                images: self.images.get(&entry.id).cloned().unwrap_or_default(),
                lock: self.locks.get(&entry.id).cloned(),
            })
            .collect();
        let index = Index {
            version,
            notes,
            active: self.active,
            shelves: self.shelves.clone(),
            library,
            last_shelf: self.last_shelf.clone(),
            authed: true,
        };
        let json = Zeroizing::new(serde_json::to_vec(&index).expect("the index always serializes"));
        write_sealed(&self.dir.join("index.nm"), &self.key, b"index", &json)?;
        // The header's copy is only a floor for rollback checks, so writing it
        // second is safe: a crash in between leaves the index ahead of it.
        self.header.index_version = version;
        self.floor_set(version);
        self.write_header()
    }

    /// Sets where the highest note list version is kept outside the folder.
    pub fn set_floor_store(&mut self, store: Box<dyn FloorStore>) {
        self.floor = Some(store);
    }

    /// Names this vault's value in the store, from a hash of the vault key, so
    /// the sample vault and a replaced vault do not share a floor.
    fn floor_id(&self) -> String {
        hex(&derived_key(b"hushpad rollback floor", &self.key)[..8])
    }

    fn floor_get(&self) -> Option<u64> {
        self.floor.as_ref()?.get(&self.floor_id())
    }

    fn floor_set(&self, version: u64) {
        if let Some(store) = &self.floor {
            store.set(&self.floor_id(), version);
        }
    }

}

impl Vault {
    // ---- Library ----

    pub fn shelves(&self) -> &[Shelf] {
        &self.shelves
    }

    pub fn library(&self) -> &[LibraryEntry] {
        &self.library
    }

    /// The shelf the last note was put away on. None means the top, or no note yet.
    pub fn last_shelf(&self) -> Option<&str> {
        self.last_shelf.as_deref()
    }

    /// Reads a library note's text, for opening it into a tab. A note with a
    /// password gives None: its tab asks for the password instead.
    pub fn read_library_note(&self, id: &str) -> Result<Option<String>> {
        if !self.library.iter().any(|e| e.id == id) {
            return Err(Error::Corrupt("The library".into()));
        }
        if self.locks.contains_key(id) {
            return Ok(None);
        }
        match self.read_note(id, &self.key) {
            Ok((_, text)) => Ok(Some(text)),
            Err(Error::Io(e)) if e.kind() == io::ErrorKind::NotFound => Ok(Some(String::new())),
            Err(e) => Err(e),
        }
    }

    /// The library name and shelf a tab note had before it came out of the library.
    pub fn was_in_library(&self, id: &str) -> Option<&Placement> {
        self.was.get(id)
    }

    fn library_state(&self) -> LibraryState {
        LibraryState {
            order: self.order.clone(),
            active: self.active,
            shelves: self.shelves.clone(),
            library: self.library.clone(),
            last_shelf: self.last_shelf.clone(),
            was: self.was.clone(),
        }
    }

    /// Writes the index, and puts the library state back if the write fails.
    fn write_index_or_restore(&mut self, before: LibraryState) -> Result<()> {
        let result = self.write_index();
        if result.is_err() {
            self.order = before.order;
            self.active = before.active;
            self.shelves = before.shelves;
            self.library = before.library;
            self.last_shelf = before.last_shelf;
            self.was = before.was;
        }
        result
    }

    /// Adds a shelf inside `parent` (None for the top) and returns its id.
    /// Shelves nest to any depth.
    pub fn add_shelf(&mut self, name: &str, parent: Option<&str>) -> Result<String> {
        if parent.is_some_and(|p| !self.shelves.iter().any(|s| s.id == p)) {
            return Err(Error::Corrupt("The library".into()));
        }
        let before = self.library_state();
        let id = new_note_id();
        self.shelves.push(Shelf {
            id: id.clone(),
            name: name.to_string(),
            parent: parent.map(str::to_string),
        });
        self.write_index_or_restore(before)?;
        Ok(id)
    }

    /// `id` and every shelf inside it, to any depth. A loop in a damaged index ends the walk.
    pub fn shelf_subtree(&self, id: &str) -> Vec<String> {
        let mut out = vec![id.to_string()];
        let mut at = 0;
        while at < out.len() {
            let parent = out[at].clone();
            for s in &self.shelves {
                if s.parent.as_deref() == Some(parent.as_str()) && !out.contains(&s.id) {
                    out.push(s.id.clone());
                }
            }
            at += 1;
        }
        out
    }

    /// How many shelves sit inside `id` and how many notes sit in `id` or those shelves.
    pub fn shelf_counts(&self, id: &str) -> (usize, usize) {
        let tree = self.shelf_subtree(id);
        let notes = self
            .library
            .iter()
            .filter(|e| e.shelf.as_deref().is_some_and(|s| tree.iter().any(|t| t == s)))
            .count();
        (tree.len() - 1, notes)
    }

    /// Renames a shelf, in one index write. If the write fails, nothing changes.
    pub fn rename_shelf(&mut self, id: &str, name: &str) -> Result<()> {
        let Some(at) = self.shelves.iter().position(|s| s.id == id) else {
            return Err(Error::Corrupt("The library".into()));
        };
        let before = self.library_state();
        self.shelves[at].name = name.to_string();
        self.write_index_or_restore(before)
    }

    /// Renames a note in the library, in one index write. If the write fails, nothing changes.
    pub fn rename_library_note(&mut self, id: &str, name: &str) -> Result<()> {
        let Some(at) = self.library.iter().position(|e| e.id == id) else {
            return Err(Error::Corrupt("The library".into()));
        };
        let before = self.library_state();
        self.library[at].name = name.to_string();
        self.write_index_or_restore(before)
    }

    /// Moves a library note onto `shelf` (None for the top), and names it `name` when
    /// given, in one index write. If the write fails, nothing changes.
    pub fn move_library_note(&mut self, id: &str, shelf: Option<&str>, name: Option<&str>) -> Result<()> {
        let Some(at) = self.library.iter().position(|e| e.id == id) else {
            return Err(Error::Corrupt("The library".into()));
        };
        if shelf.is_some_and(|p| !self.shelves.iter().any(|s| s.id == p)) {
            return Err(Error::Corrupt("The library".into()));
        }
        let before = self.library_state();
        self.library[at].shelf = shelf.map(str::to_string);
        if let Some(name) = name {
            self.library[at].name = name.to_string();
        }
        self.write_index_or_restore(before)
    }

    /// Moves a shelf, with everything in it, inside `parent` (None for the top), and
    /// names it `name` when given. A shelf cannot go into itself or one of its own
    /// shelves. If the write fails, nothing changes.
    pub fn move_shelf(&mut self, id: &str, parent: Option<&str>, name: Option<&str>) -> Result<()> {
        let Some(at) = self.shelves.iter().position(|s| s.id == id) else {
            return Err(Error::Corrupt("The library".into()));
        };
        if let Some(p) = parent
            && (!self.shelves.iter().any(|s| s.id == p) || self.shelf_subtree(id).iter().any(|s| s == p))
        {
            return Err(Error::Corrupt("The library".into()));
        }
        let before = self.library_state();
        self.shelves[at].parent = parent.map(str::to_string);
        if let Some(name) = name {
            self.shelves[at].name = name.to_string();
        }
        self.write_index_or_restore(before)
    }

    /// Deletes a note from the library for good, with its file and images.
    /// The index is written first, so a failed write deletes nothing.
    pub fn delete_library_note(&mut self, id: &str) -> Result<()> {
        if !self.library.iter().any(|e| e.id == id) {
            return Err(Error::Corrupt("The library".into()));
        }
        let before = self.library_state();
        self.library.retain(|e| e.id != id);
        self.write_index_or_restore(before)?;
        let _ = self.delete_note(id);
        Ok(())
    }

    /// Deletes a shelf, the shelves inside it and every note on them, for good.
    /// The index is written first, so a failed write deletes nothing.
    pub fn delete_shelf(&mut self, id: &str) -> Result<()> {
        if !self.shelves.iter().any(|s| s.id == id) {
            return Err(Error::Corrupt("The library".into()));
        }
        let tree = self.shelf_subtree(id);
        let doomed: Vec<String> = self
            .library
            .iter()
            .filter(|e| e.shelf.as_deref().is_some_and(|s| tree.iter().any(|t| t == s)))
            .map(|e| e.id.clone())
            .collect();
        let before = self.library_state();
        self.shelves.retain(|s| !tree.contains(&s.id));
        self.library.retain(|e| !doomed.contains(&e.id));
        if self.last_shelf.as_ref().is_some_and(|s| tree.contains(s)) {
            self.last_shelf = None;
        }
        self.write_index_or_restore(before)?;
        for note in &doomed {
            let _ = self.delete_note(note);
        }
        Ok(())
    }

    /// Puts a tab note away on `shelf` and records the new tab order, in one
    /// index write. The note's file stays where it is. If the write fails,
    /// nothing changes in memory.
    pub fn move_to_library(
        &mut self,
        id: &str,
        name: &str,
        shelf: Option<&str>,
        date: u64,
        order: &[String],
        active: usize,
    ) -> Result<()> {
        if order.iter().any(|n| n == id)
            || self.library.iter().any(|e| e.id == id)
            || shelf.is_some_and(|s| !self.shelves.iter().any(|x| x.id == s))
        {
            return Err(Error::Corrupt("The library".into()));
        }
        let before = self.library_state();
        self.order = order.to_vec();
        self.active = active;
        self.was.remove(id);
        self.library.push(LibraryEntry {
            id: id.to_string(),
            name: name.to_string(),
            shelf: shelf.map(str::to_string),
            date,
        });
        self.last_shelf = shelf.map(str::to_string);
        self.write_index_or_restore(before)
    }

    /// Takes a note out of the library and records the new tab order, in one
    /// index write. The note remembers its library name and shelf, so moving it
    /// back can offer them.
    pub fn move_from_library(&mut self, id: &str, order: &[String], active: usize) -> Result<()> {
        let Some(at) = self.library.iter().position(|e| e.id == id) else {
            return Err(Error::Corrupt("The library".into()));
        };
        if !order.iter().any(|n| n == id) {
            return Err(Error::Corrupt("The library".into()));
        }
        let before = self.library_state();
        let entry = self.library.remove(at);
        self.was.insert(
            id.to_string(),
            Placement {
                name: entry.name,
                shelf: entry.shelf,
            },
        );
        self.order = order.to_vec();
        self.active = active;
        self.write_index_or_restore(before)
    }

}

impl Vault {
    // ---- Images ----

    /// Encrypts an image for `note_id` and returns its new id.
    pub fn save_image(&mut self, note_id: &str, bytes: &[u8]) -> Result<String> {
        let key = Zeroizing::new(*self.key_for(note_id).ok_or(Error::Locked)?);
        fs::create_dir_all(self.images_dir())?;
        let id = new_note_id();
        write_sealed(&self.image_path(&id), &key, format!("image:{id}").as_bytes(), bytes)?;
        Ok(id)
    }

    /// What an editor needs to show `note_id`'s images, or None while the note is locked.
    pub fn image_source(&self, note_id: &str) -> Option<ImageSource> {
        let mut keys = vec![Zeroizing::new(*self.key_for(note_id)?)];
        if self.locks.contains_key(note_id) {
            keys.push(self.key.clone());
        }
        Some(ImageSource {
            dir: self.images_dir(),
            keys,
        })
    }

    /// Re-seals images from whichever of `from` opens them to `to`.
    fn reseal_images(&self, ids: &[String], from: &[&[u8; 32]], to: &[u8; 32]) -> Result<()> {
        for id in ids {
            let path = self.image_path(id);
            let aad = format!("image:{id}");
            if let Some(bytes) = from.iter().find_map(|k| read_sealed(&path, k, aad.as_bytes(), "An image").ok()) {
                write_sealed(&path, to, aad.as_bytes(), &bytes)?;
            }
        }
        Ok(())
    }

    // ---- Note passwords ----

    /// Encrypts in-memory data under the vault key for the editor's undo history. The result is
    /// the nonce then the ciphertext. `aad` ties it to its use, such as the note's id.
    pub fn seal_blob(&self, aad: &[u8], plain: &[u8]) -> Vec<u8> {
        let (nonce, sealed) = seal(&self.key, aad, plain);
        [nonce.as_slice(), &sealed].concat()
    }

    /// Opens what `seal_blob` made. None for a wrong key, other `aad` or damaged bytes.
    pub fn open_blob(&self, aad: &[u8], blob: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        let (nonce, sealed) = blob.split_at_checked(NONCE_LEN)?;
        open(&self.key, nonce, aad, sealed)
    }

    /// The escrow public key from the header as its tag vouched for it.
    pub fn escrow_public(&self) -> Option<[u8; 32]> {
        self.escrow_pub
    }

    pub fn note_lock(&self, id: &str) -> Option<&NoteLock> {
        self.locks.get(id)
    }

    /// Puts a password on a note. `key` and `lock` come from `new_note_lock`.
    /// The index goes first: if a crash follows, the note still opens, since
    /// opening falls back to the vault key.
    pub fn protect_note(&mut self, id: &str, key: Key32, lock: NoteLock, text: &str) -> Result<()> {
        self.locks.insert(id.to_string(), lock);
        self.write_index()?;
        self.write_note(id, text, &key)?;
        let images = self.images.get(id).cloned().unwrap_or_default();
        self.reseal_images(&images, &[&self.key], &key)?;
        self.note_keys.insert(id.to_string(), key);
        Ok(())
    }

    /// Removes a note's password. The note goes back under the vault key
    /// before the index forgets the lock, so a crash never strands it.
    pub fn unprotect_note(&mut self, id: &str, text: &str) -> Result<()> {
        let note_key = self.note_keys.get(id).cloned().ok_or(Error::Locked)?;
        let vault_key = self.key.clone();
        self.write_note(id, text, &vault_key)?;
        let images = self.images.get(id).cloned().unwrap_or_default();
        self.reseal_images(&images, &[&note_key, &vault_key], &vault_key)?;
        self.locks.remove(id);
        self.note_keys.remove(id);
        self.write_index()
    }

    /// Decrypts a protected note with its key and keeps the key for saving.
    pub fn open_note(&mut self, id: &str, key: Key32) -> Result<String> {
        let read = match self.read_note(id, &key) {
            // An interrupted protect_note can leave the note under the vault key.
            Err(Error::Corrupt(_)) => self.read_note(id, &self.key),
            other => other,
        };
        let (version, text) = match read {
            Ok(found) => found,
            // A protected note that was still empty has no file yet.
            Err(Error::Io(e)) if e.kind() == io::ErrorKind::NotFound => (0, String::new()),
            Err(e) => return Err(e),
        };
        let listed = self.versions.get(id).copied().unwrap_or(0);
        self.versions.insert(id.to_string(), version.max(listed));
        self.images.insert(id.to_string(), image_refs(&text));
        self.note_keys.insert(id.to_string(), key);
        if let Some(lock) = self.locks.get_mut(id) {
            lock.failures = Failures::default();
        }
        Ok(text)
    }

    /// Forgets an opened note's key, so it needs its password again.
    pub fn close_note(&mut self, id: &str) {
        self.note_keys.remove(id);
    }

    /// Counts a wrong note password and returns the seconds to wait before
    /// the next try: 1, 2, 4 and so on up to 5 minutes.
    pub fn note_failure(&mut self, id: &str, now: u64) -> Result<u64> {
        let Some(lock) = self.locks.get_mut(id) else {
            return Ok(0);
        };
        lock.failures.count += 1;
        let delay = (1u64 << (lock.failures.count - 1).min(9)).min(300);
        lock.failures.until = now + delay;
        self.write_index()?;
        Ok(delay)
    }

    /// Writes the header with a fresh tag. Until `load` has tagged a 1.0.0
    /// candidate vault, it is written as it came.
    pub fn write_header(&self) -> Result<()> {
        let mut header = self.header.clone();
        if !self.legacy {
            header.auth = Some(header_tag(&self.key, &header));
            write_backup(&self.dir, &header);
        }
        write_header(&self.dir, &header)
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
    fn old_vault_folder_moves_once() {
        let tmp = TempDir::new("rename");
        let (old, new) = (tmp.0.join("NoteMaster"), tmp.0.join("Hushpad"));
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("vault.json"), b"old").unwrap();
        assert_eq!(move_old_dir(&old, &new), new);
        assert!(!old.exists());
        assert_eq!(fs::read(new.join("vault.json")).unwrap(), b"old");

        // With both present, the new folder wins and the old one stays put.
        fs::create_dir_all(&old).unwrap();
        assert_eq!(move_old_dir(&old, &new), new);
        assert!(old.exists());

        // Nothing to move on a fresh install.
        let fresh = tmp.0.join("fresh");
        assert_eq!(move_old_dir(&tmp.0.join("none"), &fresh), fresh);
        assert!(!fresh.exists());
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
                ("two".into(), Some("émoji 😀".into())),
                ("one".into(), Some("# First\n- [ ] task".into())),
                ("three".into(), Some(String::new())),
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
        assert_eq!(loaded.notes, vec![("a".into(), Some("alpha".into()))]);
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
        assert_eq!(loaded.notes[0].1.as_deref(), Some("v1"));
        assert_eq!(loaded.warnings.len(), 1);
    }

    #[derive(Clone, Default)]
    struct MemFloor(std::sync::Arc<std::sync::Mutex<HashMap<String, u64>>>);

    impl FloorStore for MemFloor {
        fn get(&self, id: &str) -> Option<u64> {
            self.0.lock().unwrap().get(id).copied()
        }
        fn set(&self, id: &str, version: u64) {
            self.0.lock().unwrap().insert(id.into(), version);
        }
    }

    #[test]
    fn restoring_the_whole_folder_warns_once_and_a_new_pc_does_not() {
        let tmp = TempDir::new("floor");
        let store = MemFloor::default();
        let mut vault = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        vault.set_floor_store(Box::new(store.clone()));
        vault.save_note("a", "v1").unwrap();
        vault.save_index(&["a".into()], 0).unwrap();
        let old = (fs::read(tmp.0.join("index.nm")).unwrap(), fs::read(header_path(&tmp.0)).unwrap());
        vault.save_index(&["a".into()], 0).unwrap();
        vault.save_index(&["a".into()], 0).unwrap();
        // Index and header go back together, so neither check inside the folder sees it.
        fs::write(tmp.0.join("index.nm"), &old.0).unwrap();
        fs::write(header_path(&tmp.0), &old.1).unwrap();

        // A PC with no stored value has nothing to compare with.
        let mut fresh = reopen(&tmp.0);
        fresh.set_floor_store(Box::new(MemFloor::default()));
        assert!(fresh.load().unwrap().warnings.is_empty());

        let mut again = reopen(&tmp.0);
        again.set_floor_store(Box::new(store.clone()));
        let warnings = again.load().unwrap().warnings;
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("whole folder"));
        // The warning does not lock anything and does not repeat.
        let mut third = reopen(&tmp.0);
        third.set_floor_store(Box::new(store));
        assert!(third.load().unwrap().warnings.is_empty());
    }

    #[test]
    fn ordinary_saves_raise_the_floor_and_never_warn() {
        let tmp = TempDir::new("floor2");
        let store = MemFloor::default();
        let mut vault = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        vault.set_floor_store(Box::new(store.clone()));
        vault.save_index(&[], 0).unwrap();
        vault.save_index(&[], 0).unwrap();
        assert_eq!(store.get(&vault.floor_id()), Some(vault.header.index_version));
        let mut again = reopen(&tmp.0);
        again.set_floor_store(Box::new(store));
        assert!(again.load().unwrap().warnings.is_empty());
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
        assert_eq!(loaded.notes[0].1.as_deref(), Some("v2"));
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

    const ID_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const ID_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    fn reopen(dir: &Path) -> Vault {
        Vault::open_with_recovery(dir, read_header(dir).unwrap(), &[1u8; 32]).unwrap()
    }

    #[test]
    fn image_refs_find_only_valid_ids() {
        let text = format!("![a](nm:{ID_A})\n![b](nm:{ID_A}) ![c](nm:../../etc)\n[x](nm:{ID_B})");
        assert_eq!(image_refs(&text), vec![ID_A.to_string(), ID_B.to_string()]);
        assert!(!is_id("../escape"));
    }

    #[test]
    fn images_round_trip_and_orphans_get_removed() {
        let tmp = TempDir::new("images");
        let mut vault = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        let kept = vault.save_image(ID_A, b"png bytes").unwrap();
        let orphan = vault.save_image(ID_A, b"never referenced").unwrap();
        vault.save_note(ID_A, &format!("![image](nm:{kept})")).unwrap();
        vault.save_index(&[ID_A.into()], 0).unwrap();
        assert_eq!(vault.image_source(ID_A).unwrap().load(&kept).unwrap().as_slice(), b"png bytes");

        let mut v = reopen(&tmp.0);
        v.load().unwrap();
        assert!(tmp.0.join(format!("images/{kept}.nm")).exists());
        assert!(!tmp.0.join(format!("images/{orphan}.nm")).exists());

        // Deleting the note takes its images with it.
        v.delete_note(ID_A).unwrap();
        assert!(!tmp.0.join(format!("images/{kept}.nm")).exists());
    }

    #[test]
    fn sealed_blobs_open_only_with_the_vault_key_and_their_aad_and_touch_no_file() {
        let tmp = TempDir::new("blob");
        let vault = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        let files = || {
            let mut v: Vec<_> = walk(&tmp.0);
            v.sort();
            v
        };
        let before = files();
        let blob = vault.seal_blob(b"undo:a", b"secret steps");
        assert_eq!(files(), before);
        assert!(!blob.windows(6).any(|w| w == b"secret"));
        assert_eq!(vault.open_blob(b"undo:a", &blob).unwrap().as_slice(), b"secret steps");
        assert!(vault.open_blob(b"undo:b", &blob).is_none());
        assert!(vault.open_blob(b"undo:a", &blob[..10]).is_none());
        let other = Vault::create(&TempDir::new("blob2").0, &[2u8; 32], FAST).unwrap();
        assert!(other.open_blob(b"undo:a", &blob).is_none());
    }

    fn walk(dir: &Path) -> Vec<(PathBuf, u64, Vec<u8>)> {
        let mut out = Vec::new();
        for e in fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                out.extend(walk(&p));
            } else {
                out.push((p.clone(), e.metadata().unwrap().len(), fs::read(&p).unwrap()));
            }
        }
        out
    }

    #[test]
    fn image_files_hold_no_plaintext() {
        let tmp = TempDir::new("image-plain");
        let mut vault = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        let id = vault.save_image(ID_A, b"\x89PNG secret pixels").unwrap();
        let bytes = fs::read(tmp.0.join(format!("images/{id}.nm"))).unwrap();
        assert!(!bytes.windows(4).any(|w| w == b"\x89PNG"));
    }

    #[test]
    fn protected_note_opens_with_password_or_recovery_but_not_the_vault_key() {
        let tmp = TempDir::new("protect");
        let mut vault = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        let image = vault.save_image(ID_A, b"picture").unwrap();
        let text = format!("secret plans\n![x](nm:{image})");
        vault.save_note(ID_A, &text).unwrap();
        vault.save_note(ID_B, "plain").unwrap();
        vault.save_index(&[ID_A.into(), ID_B.into()], 0).unwrap();

        let escrow = vault.escrow_public().unwrap();
        let (key, lock) = new_note_lock_with(&escrow, ID_A, "hunter2", FAST);
        vault.protect_note(ID_A, key, lock, &text).unwrap();
        vault.save_note(ID_A, &text).unwrap();

        let mut v = reopen(&tmp.0);
        let loaded = v.load().unwrap();
        assert_eq!(loaded.notes, vec![(ID_A.into(), None), (ID_B.into(), Some("plain".into()))]);
        assert!(loaded.warnings.is_empty());
        // The image survives cleanup though its note is locked, and the
        // vault key alone can't read the note or the image.
        assert!(tmp.0.join(format!("images/{image}.nm")).exists());
        assert!(v.read_note(ID_A, &v.key).is_err());
        assert!(v.image_source(ID_A).is_none());
        assert!(matches!(v.save_note(ID_A, "overwrite"), Err(Error::Locked)));

        let lock = v.note_lock(ID_A).unwrap().clone();
        assert!(matches!(note_key_from_password(&lock, ID_A, "wrong"), Err(Error::WrongKey)));
        let by_password = note_key_from_password(&lock, ID_A, "hunter2").unwrap();
        let by_recovery = note_key_from_recovery(&v.header, &lock, ID_A, &[1u8; 32]).unwrap();
        assert_eq!(*by_password, *by_recovery);
        assert!(note_key_from_recovery(&v.header, &lock, ID_A, &[9u8; 32]).is_err());
        // The lock is bound to its note id.
        assert!(note_key_from_password(&lock, ID_B, "hunter2").is_err());

        assert_eq!(v.open_note(ID_A, by_password).unwrap(), text);
        assert_eq!(v.image_source(ID_A).unwrap().load(&image).unwrap().as_slice(), b"picture");

        // Removing the password puts the note back under the vault key.
        v.unprotect_note(ID_A, &text).unwrap();
        let mut v = reopen(&tmp.0);
        assert_eq!(v.load().unwrap().notes[0].1.as_deref(), Some(text.as_str()));
        assert_eq!(v.image_source(ID_A).unwrap().load(&image).unwrap().as_slice(), b"picture");
    }

    #[test]
    fn note_files_hold_no_plaintext_after_protecting() {
        let tmp = TempDir::new("protect-plain");
        let mut vault = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        vault.save_index(&[ID_A.into()], 0).unwrap();
        let (key, lock) = new_note_lock_with(&vault.escrow_public().unwrap(), ID_A, "pw", FAST);
        vault.protect_note(ID_A, key, lock, "correct horse battery").unwrap();
        for dir in [tmp.0.clone(), tmp.0.join("notes")] {
            for entry in fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_file() {
                    assert!(!fs::read(&path).unwrap().windows(5).any(|w| w == b"horse"), "{path:?}");
                }
            }
        }
    }

    #[test]
    fn wrong_note_passwords_back_off_and_persist() {
        let tmp = TempDir::new("note-failures");
        let mut vault = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        vault.save_index(&[ID_A.into()], 0).unwrap();
        let (key, lock) = new_note_lock_with(&vault.escrow_public().unwrap(), ID_A, "pw", FAST);
        vault.protect_note(ID_A, key, lock, "x").unwrap();
        assert_eq!(vault.note_failure(ID_A, 100).unwrap(), 1);
        assert_eq!(vault.note_failure(ID_A, 100).unwrap(), 2);
        assert_eq!(vault.note_failure(ID_A, 100).unwrap(), 4);

        let mut v = reopen(&tmp.0);
        v.load().unwrap();
        let failures = &v.note_lock(ID_A).unwrap().failures;
        assert_eq!((failures.count, failures.until), (3, 104));
    }

    const HELLO: [u8; 32] = [7u8; 32];
    const WRONG_KEY: [u8; 32] = [8u8; 32];

    /// A vault with a Windows Hello copy, so its recovery counter is sealed.
    fn vault_with_hello(name: &str) -> (TempDir, Vault) {
        let tmp = TempDir::new(name);
        let mut vault = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        vault.set_hello(&HELLO, &[2u8; 32]).unwrap();
        (tmp, vault)
    }

    /// Edits vault.json the way a writer without the vault key can.
    fn edit_header(dir: &Path, change: impl FnOnce(&mut Header)) {
        let mut header = read_header(dir).unwrap();
        change(&mut header);
        write_header(dir, &header).unwrap();
    }

    fn sealed_count(dir: &Path) -> Failures {
        let header = read_header(dir).unwrap();
        open_counter(&counter_key(&HELLO), header.counter.as_ref().unwrap()).unwrap()
    }

    fn wrong_key(dir: &Path, hello: Option<&[u8; 32]>, now: u64) -> Recovery {
        recover(dir, &WRONG_KEY, hello, now)
    }

    /// Turns a vault into what a 1.0.0 candidate wrote: no header tag, a Hello
    /// wrap from before the counter seal, a plain counter, an index without the marker.
    fn make_legacy(dir: &Path, vault: &Vault, failures: Failures) {
        let mut header = read_header(dir).unwrap();
        header.auth = None;
        header.counter = None;
        header.failures = failures;
        let challenge = header.hello_challenge().unwrap();
        header.wraps.retain(|w| !matches!(w, Wrap::Hello { .. }));
        let (nonce, sealed) = seal(&HELLO, OLD_HELLO_WRAP_AAD, vault.key.as_ref());
        header.wraps.push(Wrap::Hello {
            challenge: hex(&challenge),
            nonce: hex(&nonce),
            sealed: hex(&sealed),
        });
        write_header(dir, &header).unwrap();
        let path = dir.join("index.nm");
        let plain = read_sealed(&path, &vault.key, b"index", "index").unwrap();
        let mut value: serde_json::Value = serde_json::from_slice(&plain).unwrap();
        value.as_object_mut().unwrap().remove("authed");
        write_sealed(&path, &vault.key, b"index", &serde_json::to_vec(&value).unwrap()).unwrap();
    }

    #[test]
    fn unhex_rejects_anything_but_ascii_hex_digits() {
        assert_eq!(unhex("0aFf").unwrap(), [0x0a, 0xff]);
        // Four bytes of two characters each: slicing at byte 2 would panic.
        assert!(matches!(unhex("\u{e9}\u{e9}"), Err(Error::Corrupt(_))));
        assert!(matches!(unhex("+1"), Err(Error::Corrupt(_))));
        assert!(matches!(unhex("zz"), Err(Error::Corrupt(_))));
        assert!(matches!(unhex("abc"), Err(Error::Corrupt(_))));
    }

    #[test]
    fn a_non_ascii_hex_field_is_a_damaged_vault_not_a_panic() {
        let (tmp, _vault) = vault_with_hello("hostile-hex");
        edit_header(&tmp.0, |h| {
            for w in &mut h.wraps {
                match w {
                    Wrap::Hello { challenge, .. } => *challenge = "\u{e9}\u{e9}".into(),
                    Wrap::Recovery { salt, .. } => *salt = "\u{e9}\u{e9}".into(),
                }
            }
        });
        let header = read_header(&tmp.0).unwrap();
        assert!(header.hello_challenge().is_none());
        assert!(matches!(Vault::open_with_recovery(&tmp.0, header, &[1u8; 32]), Err(Error::Corrupt(_))));
    }

    #[test]
    fn recovery_kdf_settings_other_than_the_ones_written_are_refused() {
        let hostile = [(0, 3, 1), (256 * 1024, 3, 0), (256 * 1024, u32::MAX, 1), (u32::MAX, 3, 1), (64, 1, 2)];
        for (m_kib, t, p) in hostile {
            let (tmp, _vault) = vault_with_hello("hostile-kdf");
            edit_header(&tmp.0, |h| {
                for w in &mut h.wraps {
                    if let Wrap::Recovery { m_kib: m, t: tt, p: pp, .. } = w {
                        (*m, *tt, *pp) = (m_kib, t, p);
                    }
                }
            });
            let header = read_header(&tmp.0).unwrap();
            let started = std::time::Instant::now();
            assert!(
                matches!(Vault::open_with_recovery(&tmp.0, header, &[1u8; 32]), Err(Error::Corrupt(_))),
                "{m_kib} {t} {p}"
            );
            assert!(started.elapsed().as_secs() < 5, "Argon2 ran for {m_kib} {t} {p}");
        }
        assert!(recovery_kdf(RECOVERY_KDF.m_kib, RECOVERY_KDF.t, RECOVERY_KDF.p).is_ok());
    }

    #[test]
    fn a_failure_deadline_far_in_the_future_is_capped_at_five_minutes() {
        let (tmp, _vault) = vault_with_hello("hostile-until-sealed");
        edit_header(&tmp.0, |h| {
            h.counter = Some(seal_counter(&counter_key(&HELLO), &Failures { count: 1, until: u64::MAX }));
        });
        assert!(matches!(wrong_key(&tmp.0, Some(&HELLO), 1000), Recovery::Wait(300)));

        let (tmp, vault) = vault_with_hello("hostile-until-plain");
        make_legacy(&tmp.0, &vault, Failures { count: 1, until: u64::MAX });
        assert!(matches!(wrong_key(&tmp.0, Some(&HELLO), 1000), Recovery::Wait(300)));
    }

    #[test]
    fn recovery_waits_out_the_delay_then_counts_again() {
        let (tmp, _vault) = vault_with_hello("recovery-wait");
        let mut now = 1000;
        let mut waits = Vec::new();
        for _ in 0..12 {
            match wrong_key(&tmp.0, Some(&HELLO), now) {
                Recovery::Wrong(RecoveryFailure::Wait(w)) => {
                    waits.push(w);
                    // Too early: refused without a count.
                    assert!(matches!(wrong_key(&tmp.0, Some(&HELLO), now), Recovery::Wait(_)));
                    now += w;
                }
                _ => panic!("expected a wait"),
            }
        }
        assert_eq!(waits, [1, 2, 4, 8, 16, 32, 64, 128, 256, 300, 300, 300]);
        let count = sealed_count(&tmp.0);
        assert_eq!(count.count, 12);
        // The plain counter stays at zero while the sealed one is in use.
        assert_eq!(read_header(&tmp.0).unwrap().failures, Failures::default());
    }

    #[test]
    fn right_recovery_key_resets_the_count() {
        let (tmp, _vault) = vault_with_hello("recovery-reset");
        wrong_key(&tmp.0, Some(&HELLO), 50);
        wrong_key(&tmp.0, Some(&HELLO), 60);
        assert_eq!(sealed_count(&tmp.0).count, 2);
        assert!(matches!(recover(&tmp.0, &[1u8; 32], Some(&HELLO), 70), Recovery::Opened(_)));
        assert_eq!(sealed_count(&tmp.0), Failures::default());
        assert!(matches!(wrong_key(&tmp.0, Some(&HELLO), 70), Recovery::Wrong(RecoveryFailure::Wait(1))));
    }

    #[test]
    fn nth_wrong_recovery_key_erases_the_vault() {
        let (tmp, mut vault) = vault_with_hello("recovery-erase");
        vault.header.settings.wipe_after = Some(3);
        vault.write_header().unwrap();
        assert!(matches!(wrong_key(&tmp.0, Some(&HELLO), 0), Recovery::Wrong(RecoveryFailure::Wait(1))));
        assert!(matches!(wrong_key(&tmp.0, Some(&HELLO), 1), Recovery::Wrong(RecoveryFailure::Wait(2))));
        assert!(tmp.0.join("vault.json").exists());
        assert!(matches!(wrong_key(&tmp.0, Some(&HELLO), 3), Recovery::Wrong(RecoveryFailure::Erased)));
        assert!(!tmp.0.join("vault.json").exists());
        assert!(!tmp.0.join("notes").exists());
    }

    #[test]
    fn without_hello_the_third_wrong_key_erases_the_vault_and_the_count_is_on_disk() {
        let (tmp, _vault) = vault_with_hello("recovery-no-hello");
        assert!(matches!(wrong_key(&tmp.0, None, 0), Recovery::Wrong(RecoveryFailure::TriesLeft(2))));
        // No delay applies, and the count is in the file, not in memory.
        assert_eq!(read_header(&tmp.0).unwrap().failures.count, 1);
        assert!(matches!(wrong_key(&tmp.0, None, 0), Recovery::Wrong(RecoveryFailure::TriesLeft(1))));
        assert!(matches!(wrong_key(&tmp.0, None, 0), Recovery::Wrong(RecoveryFailure::Erased)));
        assert!(!tmp.0.join("vault.json").exists());
        assert!(!tmp.0.join("index.nm").exists());
    }

    #[test]
    fn a_hello_key_that_does_not_match_counts_as_no_hello() {
        let (tmp, _vault) = vault_with_hello("recovery-stale-hello");
        let stale = [9u8; 32];
        assert!(matches!(wrong_key(&tmp.0, Some(&stale), 0), Recovery::Wrong(RecoveryFailure::TriesLeft(2))));
    }

    #[test]
    fn right_recovery_key_opens_without_hello() {
        let (tmp, _vault) = vault_with_hello("recovery-open-no-hello");
        wrong_key(&tmp.0, None, 0);
        assert!(matches!(recover(&tmp.0, &[1u8; 32], None, 0), Recovery::Opened(_)));
        assert_eq!(read_header(&tmp.0).unwrap().failures, Failures::default());
    }

    #[test]
    fn an_edited_or_removed_counter_is_caught() {
        let (tmp, _vault) = vault_with_hello("counter-edit");
        edit_header(&tmp.0, |h| h.counter = None);
        assert!(matches!(wrong_key(&tmp.0, Some(&HELLO), 0), Recovery::Failed(Error::Tampered)));

        let (tmp, _vault) = vault_with_hello("counter-forged");
        let forged = seal_counter(&[3u8; 32], &Failures::default());
        edit_header(&tmp.0, |h| h.counter = Some(forged));
        assert!(matches!(wrong_key(&tmp.0, Some(&HELLO), 0), Recovery::Failed(Error::Tampered)));
        assert!(tmp.0.join("vault.json").exists());
    }

    #[test]
    fn a_1_0_0_candidate_vault_opens_and_moves_to_the_new_format() {
        let (tmp, vault) = vault_with_hello("legacy-hello");
        let note = ID_A.to_string();
        let mut vault = vault;
        vault.save_note(&note, "kept").unwrap();
        vault.save_index(&[note.clone()], 0).unwrap();
        make_legacy(&tmp.0, &vault, Failures { count: 2, until: 0 });
        drop(vault);
        let before = read_header(&tmp.0).unwrap();
        assert!(before.auth.is_none() && before.counter.is_none());

        let mut v = Vault::open_with_hello(&tmp.0, read_header(&tmp.0).unwrap(), &HELLO).unwrap();
        let loaded = v.load().unwrap();
        assert_eq!(loaded.notes, [(note.clone(), Some("kept".to_string()))]);
        assert!(loaded.warnings.is_empty());
        drop(v);

        let after = read_header(&tmp.0).unwrap();
        assert!(after.auth.is_some());
        assert_eq!(after.failures, Failures::default());
        assert_eq!(sealed_count(&tmp.0).count, 2);
        // The second unlock takes the new format, with no change of its own.
        let mut again = Vault::open_with_hello(&tmp.0, read_header(&tmp.0).unwrap(), &HELLO).unwrap();
        again.load().unwrap();
        let mut by_recovery = reopen(&tmp.0);
        by_recovery.load().unwrap();
        assert!(matches!(wrong_key(&tmp.0, Some(&HELLO), 5), Recovery::Wrong(RecoveryFailure::Wait(4))));
    }

    #[test]
    fn a_1_0_0_candidate_vault_also_migrates_on_a_recovery_unlock() {
        let (tmp, vault) = vault_with_hello("legacy-recovery");
        make_legacy(&tmp.0, &vault, Failures::default());
        drop(vault);
        let mut v = reopen(&tmp.0);
        v.load().unwrap();
        assert!(read_header(&tmp.0).unwrap().auth.is_some());
        drop(v);
        let mut again = reopen(&tmp.0);
        again.load().unwrap();
    }

    #[test]
    fn a_stripped_tag_is_caught_once_the_vault_has_been_tagged() {
        let (tmp, _vault) = vault_with_hello("strip-tag");
        edit_header(&tmp.0, |h| h.auth = None);
        let mut v = reopen(&tmp.0);
        assert!(matches!(v.load(), Err(Error::Tampered)));
    }

    #[test]
    fn each_vault_json_edit_the_review_names_is_caught() {
        type Edit = (&'static str, fn(&mut Header));
        let attacker = hex(PublicKey::from(&StaticSecret::from([5u8; 32])).as_bytes());
        let edits: Vec<Edit> = vec![
            ("hide_from_capture", |h| h.settings.hide_from_capture = false),
            ("lock_after", |h| h.settings.lock_after = 9),
            ("lock_on_sleep", |h| h.settings.lock_on_sleep = !h.settings.lock_on_sleep),
            ("wipe_after", |h| h.settings.wipe_after = Some(50)),
            ("wrap_long_lines", |h| h.settings.wrap_long_lines = false),
            ("hotkey", |h| h.settings.hotkey.vk += 1),
            ("index_version up", |h| h.index_version += 5),
            ("index_version down", |h| h.index_version = h.index_version.saturating_sub(1)),
            ("tag removed from a tagged vault", |h| h.auth = None),
        ];
        for (name, change) in edits {
            let (tmp, _vault) = vault_with_hello("each-edit");
            let mut vault = reopen(&tmp.0);
            vault.save_index(&[], 0).unwrap();
            drop(vault);
            edit_header(&tmp.0, change);
            let by_recovery = Vault::open_with_recovery(&tmp.0, read_header(&tmp.0).unwrap(), &[1u8; 32]);
            let by_hello = Vault::open_with_hello(&tmp.0, read_header(&tmp.0).unwrap(), &HELLO);
            let caught = |r: Result<Vault>| match r {
                Err(Error::Tampered) => true,
                Ok(mut v) => matches!(v.load(), Err(Error::Tampered)),
                Err(_) => false,
            };
            assert!(caught(by_recovery), "recovery unlock accepted a changed {name}");
            assert!(caught(by_hello), "Hello unlock accepted a changed {name}");
        }

        // The escrow public key, swapped for the attacker's.
        let (tmp, _vault) = vault_with_hello("escrow-swap");
        edit_header(&tmp.0, |h| h.escrow.as_mut().unwrap().public = attacker.clone());
        assert!(matches!(
            Vault::open_with_hello(&tmp.0, read_header(&tmp.0).unwrap(), &HELLO),
            Err(Error::Tampered)
        ));
        assert!(matches!(
            Vault::open_with_recovery(&tmp.0, read_header(&tmp.0).unwrap(), &[1u8; 32]),
            Err(Error::Tampered)
        ));
    }

    #[test]
    fn an_edited_hello_wrap_reads_as_tampering_not_a_lost_hello_key() {
        let (tmp, _vault) = vault_with_hello("edited-wrap");
        edit_header(&tmp.0, |h| {
            for w in &mut h.wraps {
                if let Wrap::Hello { sealed, .. } = w {
                    let flipped = if sealed.starts_with('0') { "1" } else { "0" };
                    sealed.replace_range(0..1, flipped);
                }
            }
        });
        let header = read_header(&tmp.0).unwrap();
        assert!(matches!(Vault::open_with_hello(&tmp.0, header.clone(), &HELLO), Err(Error::Tampered)));
        // A Hello key that changed, such as after a PIN reset, is still just a wrong key.
        assert!(matches!(Vault::open_with_hello(&tmp.0, header, &[9u8; 32]), Err(Error::WrongKey)));
    }

    #[test]
    fn a_tagged_settings_change_is_accepted() {
        let (tmp, mut vault) = vault_with_hello("settings-tagged");
        vault.header.settings.lock_after = 9;
        vault.write_header().unwrap();
        drop(vault);
        let mut v = reopen(&tmp.0);
        v.load().unwrap();
        assert_eq!(v.header.settings.lock_after, 9);
    }

    #[test]
    fn recovery_refuses_an_escrow_key_that_is_not_the_opened_secrets() {
        let (tmp, vault) = vault_with_hello("escrow-mismatch");
        let (_key, lock) = new_note_lock_with(&vault.escrow_public().unwrap(), ID_A, "pw", FAST);
        let mut header = read_header(&tmp.0).unwrap();
        assert!(note_key_from_recovery(&header, &lock, ID_A, &[1u8; 32]).is_ok());
        header.escrow.as_mut().unwrap().public = hex(PublicKey::from(&StaticSecret::from([5u8; 32])).as_bytes());
        assert!(matches!(note_key_from_recovery(&header, &lock, ID_A, &[1u8; 32]), Err(Error::Tampered)));
    }

    #[test]
    fn old_vaults_get_escrow_on_recovery_unlock() {
        let tmp = TempDir::new("escrow");
        let mut v = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        v.header.escrow = None;
        v.write_header().unwrap();
        drop(v);
        let v = reopen(&tmp.0);
        assert!(v.escrow_public().is_some());
        assert!(read_header(&tmp.0).unwrap().escrow.is_some());
        let mut again = reopen(&tmp.0);
        again.load().unwrap();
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
    fn headers_from_before_new_settings_still_load() {
        let old = r#"{"lock_after":9,"lock_on_sleep":true,"wipe_after":null}"#;
        let s: Settings = serde_json::from_str(old).unwrap();
        assert!(s.hide_from_capture);
        assert_eq!(s.hotkey, Hotkey::default());
        assert!(s.wrap_long_lines);
    }

    #[test]
    fn default_shortcut_is_ctrl_alt_d() {
        assert_eq!(Hotkey::default(), Hotkey { mods: 0x0003, vk: b'D' as u32 });
    }

    #[test]
    fn a_saved_shortcut_beats_the_default() {
        let saved = r#"{"lock_after":9,"lock_on_sleep":true,"wipe_after":null,"hotkey":{"mods":3,"vk":78}}"#;
        let s: Settings = serde_json::from_str(saved).unwrap();
        assert_eq!(s.hotkey, Hotkey { mods: 3, vk: b'N' as u32 });
        assert_ne!(s.hotkey, Hotkey::default());
    }

    #[test]
    fn wrap_setting_survives_a_header_round_trip() {
        let tmp = TempDir::new("wrap-setting");
        Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        let mut header = read_header(&tmp.0).unwrap();
        assert!(header.settings.wrap_long_lines);
        header.settings.wrap_long_lines = false;
        write_header(&tmp.0, &header).unwrap();
        assert!(!read_header(&tmp.0).unwrap().settings.wrap_long_lines);
    }

    fn tab_ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn shelves_nest_and_survive_a_reload() {
        let tmp = TempDir::new("shelves");
        let mut v = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        let work = v.add_shelf("Work", None).unwrap();
        let mut parent = work.clone();
        for depth in 0..6 {
            parent = v.add_shelf(&format!("level {depth}"), Some(&parent)).unwrap();
        }
        assert!(v.add_shelf("orphan", Some("no such shelf")).is_err());

        let mut v = reopen(&tmp.0);
        v.load().unwrap();
        assert_eq!(v.shelves().len(), 7);
        assert_eq!(v.shelves()[0].parent, None);
        assert_eq!(v.shelves()[6].parent.as_deref(), Some(v.shelves()[5].id.as_str()));
        assert_eq!(v.shelves()[0].id, work);
    }

    #[test]
    fn a_note_moves_into_the_library_and_back() {
        let tmp = TempDir::new("library-move");
        let mut v = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        v.save_note("a", "alpha").unwrap();
        v.save_note("b", "beta").unwrap();
        v.save_index(&tab_ids(&["a", "b"]), 1).unwrap();
        let shelf = v.add_shelf("Work", None).unwrap();

        v.move_to_library("a", "Plans", Some(&shelf), 1_700_000_000, &tab_ids(&["b"]), 0).unwrap();
        assert_eq!(v.last_shelf(), Some(shelf.as_str()));
        // Never in both places.
        assert!(v.move_to_library("a", "Again", None, 1, &tab_ids(&["b"]), 0).is_err());
        assert!(v.move_to_library("b", "Bad", None, 1, &tab_ids(&["a", "b"]), 0).is_err());

        let mut v = reopen(&tmp.0);
        let loaded = v.load().unwrap();
        assert_eq!(loaded.notes, vec![("b".to_string(), Some("beta".to_string()))]);
        assert_eq!(v.library().len(), 1);
        let entry = &v.library()[0];
        assert_eq!((entry.id.as_str(), entry.name.as_str()), ("a", "Plans"));
        assert_eq!(entry.shelf.as_deref(), Some(shelf.as_str()));
        assert_eq!(entry.date, 1_700_000_000);
        assert_eq!(v.last_shelf(), Some(shelf.as_str()));

        // Its text reads without opening it, and only for a note in the library.
        assert_eq!(v.read_library_note("a").unwrap().as_deref(), Some("alpha"));
        assert!(v.read_library_note("b").is_err());

        // Out again: one copy, in the tabs, and its old place remembered.
        v.move_from_library("a", &tab_ids(&["b", "a"]), 1).unwrap();
        assert!(v.library().is_empty());
        let was = v.was_in_library("a").unwrap();
        assert_eq!((was.name.as_str(), was.shelf.as_deref()), ("Plans", Some(shelf.as_str())));
        assert!(v.move_from_library("a", &tab_ids(&["b", "a"]), 1).is_err());

        let mut v = reopen(&tmp.0);
        let loaded = v.load().unwrap();
        assert_eq!(loaded.notes.len(), 2);
        assert_eq!(loaded.notes[1], ("a".to_string(), Some("alpha".to_string())));
        assert!(v.library().is_empty());
        assert_eq!(v.was_in_library("a").unwrap().name, "Plans");
        // Putting it away again clears the memory.
        v.move_to_library("a", "Plans", None, 2, &tab_ids(&["b"]), 0).unwrap();
        assert!(v.was_in_library("a").is_none());
        assert_eq!(v.last_shelf(), None);
    }

    #[test]
    fn library_notes_keep_their_password_and_images_and_the_index_hides_names() {
        let tmp = TempDir::new("library-lock");
        let mut v = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        let escrow = v.escrow_public().unwrap();
        let (key, lock) = sample_note_lock(&escrow, "a", "pw");
        v.protect_note("a", key, lock, "secret").unwrap();
        v.save_note("b", "plain").unwrap();
        v.save_index(&tab_ids(&["a", "b"]), 0).unwrap();
        let image = v.save_image("b", b"png bytes").unwrap();
        v.save_note("b", &format!("![x](nm:{image})")).unwrap();
        v.save_index(&tab_ids(&["a", "b"]), 0).unwrap();
        v.add_shelf("Visible Shelf Name", None).unwrap();
        v.move_to_library("a", "Visible Note Name", None, 5, &tab_ids(&["b"]), 0).unwrap();
        v.move_to_library("b", "Other", None, 6, &[], 0).unwrap();

        let on_disk = fs::read(tmp.0.join("index.nm")).unwrap();
        assert!(!String::from_utf8_lossy(&on_disk).contains("Visible"));

        let mut v = reopen(&tmp.0);
        v.load().unwrap();
        assert!(v.note_lock("a").is_some());
        assert!(tmp.0.join(format!("images/{image}.nm")).exists(), "a library note's image is not an orphan");
    }

    #[test]
    fn a_failed_index_write_changes_nothing() {
        let tmp = TempDir::new("library-fail");
        let mut v = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        v.save_note("a", "alpha").unwrap();
        v.save_index(&tab_ids(&["a"]), 0).unwrap();
        let shelf = v.add_shelf("Work", None).unwrap();
        v.move_to_library("a", "Keep", Some(&shelf), 1, &[], 0).unwrap();
        v.save_note("c", "gamma").unwrap();

        // A folder where the temp file goes makes every index write fail.
        fs::create_dir(tmp.0.join("index.tmp")).unwrap();
        assert!(v.add_shelf("Nope", None).is_err());
        assert!(v.move_to_library("c", "Nope", None, 2, &[], 0).is_err());
        assert!(v.move_from_library("a", &tab_ids(&["a"]), 0).is_err());
        assert_eq!(v.shelves().len(), 1);
        assert_eq!(v.library().len(), 1);
        assert_eq!(v.last_shelf(), Some(shelf.as_str()));
        assert!(v.was_in_library("a").is_none());

        fs::remove_dir(tmp.0.join("index.tmp")).unwrap();
        let mut v = reopen(&tmp.0);
        v.load().unwrap();
        assert_eq!(v.library().len(), 1);
        assert_eq!(v.shelves().len(), 1);
    }

    #[test]
    fn library_items_rename_and_delete() {
        let tmp = TempDir::new("library-edit");
        let mut v = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        for id in ["a", "b", "c", "d"] {
            v.save_note(id, id).unwrap();
        }
        v.save_index(&tab_ids(&["a", "b", "c", "d"]), 0).unwrap();
        let work = v.add_shelf("Work", None).unwrap();
        let deep = v.add_shelf("Deep", Some(&work)).unwrap();
        let other = v.add_shelf("Other", None).unwrap();
        v.move_to_library("a", "One", Some(&work), 1, &tab_ids(&["b", "c", "d"]), 0).unwrap();
        v.move_to_library("b", "Two", Some(&deep), 2, &tab_ids(&["c", "d"]), 0).unwrap();
        v.move_to_library("c", "Three", Some(&other), 3, &tab_ids(&["d"]), 0).unwrap();
        assert_eq!(v.shelf_counts(&work), (1, 2));
        assert_eq!(v.shelf_counts(&other), (0, 1));

        v.rename_shelf(&other, "Elsewhere").unwrap();
        v.rename_library_note("c", "Third").unwrap();
        assert!(v.rename_shelf("none", "x").is_err());
        assert!(v.rename_library_note("d", "x").is_err());
        let mut v = reopen(&tmp.0);
        v.load().unwrap();
        assert!(v.shelves().iter().any(|s| s.name == "Elsewhere"));
        assert!(v.library().iter().any(|e| e.name == "Third"));

        // A failed write deletes nothing, files included.
        fs::create_dir(tmp.0.join("index.tmp")).unwrap();
        assert!(v.delete_shelf(&work).is_err());
        assert!(v.delete_library_note("c").is_err());
        assert_eq!((v.shelves().len(), v.library().len()), (3, 3));
        assert!(tmp.0.join("notes/a.nm").exists());
        fs::remove_dir(tmp.0.join("index.tmp")).unwrap();

        v.delete_shelf(&work).unwrap();
        assert_eq!((v.shelves().len(), v.library().len()), (1, 1));
        assert!(!tmp.0.join("notes/a.nm").exists());
        assert!(!tmp.0.join("notes/b.nm").exists());
        v.delete_library_note("c").unwrap();
        assert!(!tmp.0.join("notes/c.nm").exists());
        assert!(v.delete_library_note("c").is_err());
        let mut v = reopen(&tmp.0);
        v.load().unwrap();
        assert!(v.library().is_empty());
        assert_eq!(v.shelves().len(), 1);
    }

    #[test]
    fn library_items_move_and_shelves_refuse_loops() {
        let tmp = TempDir::new("library-move");
        let mut v = Vault::create(&tmp.0, &[1u8; 32], FAST).unwrap();
        for id in ["a", "b"] {
            v.save_note(id, id).unwrap();
        }
        v.save_index(&tab_ids(&["a", "b"]), 0).unwrap();
        let work = v.add_shelf("Work", None).unwrap();
        let deep = v.add_shelf("Deep", Some(&work)).unwrap();
        let other = v.add_shelf("Other", None).unwrap();
        v.move_to_library("a", "One", Some(&work), 1, &tab_ids(&["b"]), 0).unwrap();

        v.move_library_note("a", Some(&other), Some("Uno")).unwrap();
        assert_eq!(v.library()[0].shelf.as_deref(), Some(other.as_str()));
        assert_eq!(v.library()[0].name, "Uno");
        v.move_library_note("a", None, None).unwrap();
        assert_eq!((v.library()[0].shelf.clone(), v.library()[0].name.as_str()), (None, "Uno"));
        assert!(v.move_library_note("a", Some("none"), None).is_err());
        assert!(v.move_library_note("zz", None, None).is_err());

        // Not into itself, not into a shelf inside it, but fine anywhere else.
        assert!(v.move_shelf(&work, Some(&work), None).is_err());
        assert!(v.move_shelf(&work, Some(&deep), None).is_err());
        assert!(v.move_shelf(&work, Some("none"), None).is_err());
        v.move_shelf(&deep, Some(&other), Some("Deeper")).unwrap();
        v.move_shelf(&work, Some(&deep), None).unwrap();
        v.move_shelf(&deep, None, None).unwrap();
        let find = |v: &Vault, id: &str| v.shelves().iter().find(|s| s.id == id).unwrap().clone();
        assert_eq!(find(&v, &deep).parent, None);
        assert_eq!(find(&v, &deep).name, "Deeper");
        assert_eq!(find(&v, &work).parent.as_deref(), Some(deep.as_str()));

        // A failed write moves nothing.
        fs::create_dir(tmp.0.join("index.tmp")).unwrap();
        assert!(v.move_shelf(&work, None, None).is_err());
        assert!(v.move_library_note("a", Some(&other), None).is_err());
        assert_eq!(find(&v, &work).parent.as_deref(), Some(deep.as_str()));
        assert_eq!(v.library()[0].shelf, None);
        fs::remove_dir(tmp.0.join("index.tmp")).unwrap();
        let mut v = reopen(&tmp.0);
        v.load().unwrap();
        assert_eq!(find(&v, &work).parent.as_deref(), Some(deep.as_str()));
    }

    #[test]
    fn a_folder_with_notes_and_no_vault_json_is_damaged_and_refuses_setup() {
        let tmp = TempDir::new("damaged");
        let entropy = [3u8; 32];
        assert!(!damaged(&tmp.0), "a folder that isn't there is a first run");
        Vault::create(&tmp.0, &entropy, FAST).unwrap();
        assert!(!damaged(&tmp.0));
        fs::remove_file(header_path(&tmp.0)).unwrap();
        fs::remove_file(backup_path(&tmp.0)).unwrap();
        assert!(damaged(&tmp.0));
        let index = fs::read(tmp.0.join("index.nm")).unwrap();
        assert!(Vault::create(&tmp.0, &entropy, FAST).is_err());
        assert_eq!(fs::read(tmp.0.join("index.nm")).unwrap(), index, "setup left index.nm alone");
        // A notes folder with a file in it counts too.
        fs::remove_file(tmp.0.join("index.nm")).unwrap();
        assert!(!damaged(&tmp.0));
        fs::write(tmp.0.join("notes").join("x.nm"), b"x").unwrap();
        assert!(damaged(&tmp.0));
    }

    #[test]
    fn a_vault_opens_from_the_copy_kept_at_unlock_when_vault_json_is_gone() {
        let tmp = TempDir::new("backup");
        let entropy = [4u8; 32];
        let mut v = Vault::create(&tmp.0, &entropy, FAST).unwrap();
        v.save_note(ID_A, "kept").unwrap();
        v.save_index(&[ID_A.to_string()], 0).unwrap();
        // The copy is made at unlock, so a later unlock refreshes it.
        let header = read_header(&tmp.0).unwrap();
        drop(Vault::open_with_recovery(&tmp.0, header, &entropy).unwrap());
        fs::remove_file(header_path(&tmp.0)).unwrap();
        assert!(!exists(&tmp.0));
        assert!(restore_backup(&tmp.0));
        let header = read_header(&tmp.0).unwrap();
        let mut v = Vault::open_with_recovery(&tmp.0, header, &entropy).unwrap();
        let loaded = v.load().unwrap();
        assert!(loaded.notes.iter().any(|(id, t)| id == ID_A && t.as_deref() == Some("kept")));
    }

    #[test]
    fn a_damaged_copy_of_vault_json_is_not_put_back() {
        let tmp = TempDir::new("badbackup");
        Vault::create(&tmp.0, &[5u8; 32], FAST).unwrap();
        fs::remove_file(header_path(&tmp.0)).unwrap();
        fs::write(backup_path(&tmp.0), b"{ not json").unwrap();
        assert!(!restore_backup(&tmp.0));
        assert!(!exists(&tmp.0));
    }

    #[test]
    fn real_kdf_params_are_valid() {
        assert!(Params::new(RECOVERY_KDF.m_kib, RECOVERY_KDF.t, RECOVERY_KDF.p, Some(32)).is_ok());
    }
}
