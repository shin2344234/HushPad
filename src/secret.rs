//! String conversions for note text. Each result is sized before it's
//! filled, because a string that grows frees its old buffer unwiped, and
//! each is wiped when dropped.

use zeroize::Zeroizing;

/// UTF-16 to UTF-8. One UTF-16 unit never needs more than 3 bytes.
pub fn from_utf16(wide: &[u16]) -> Zeroizing<String> {
    let mut s = Zeroizing::new(String::with_capacity(wide.len() * 3));
    s.extend(char::decode_utf16(wide.iter().copied()).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)));
    s
}

/// `text.replace(from, to)` without the intermediate copies.
pub fn replace(text: &str, from: &str, to: &str) -> Zeroizing<String> {
    let n = text.matches(from).count();
    let mut s = Zeroizing::new(String::with_capacity(text.len() - n * from.len() + n * to.len()));
    let mut rest = text;
    while let Some(at) = rest.find(from) {
        s.push_str(&rest[..at]);
        s.push_str(to);
        rest = &rest[at + from.len()..];
    }
    s.push_str(rest);
    s
}

/// UTF-16 for passing to Windows.
pub fn to_utf16(text: &str) -> Zeroizing<Vec<u16>> {
    let mut wide = Zeroizing::new(Vec::with_capacity(text.len()));
    wide.extend(text.encode_utf16());
    wide
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions_match_std_without_growing() {
        let text = "a\r\nb\rc ü 😀\r";
        let wide: Vec<u16> = text.encode_utf16().collect();
        let s = from_utf16(&wide);
        assert_eq!(s.as_str(), text);
        assert!(s.capacity() >= s.len());
        for (from, to) in [("\r\n", "\r"), ("\r", "\n"), ("\r", "\r\n"), ("x", "yy")] {
            let r = replace(text, from, to);
            assert_eq!(r.as_str(), text.replace(from, to));
            assert_eq!(r.capacity(), r.len(), "{from:?} -> {to:?}");
        }
        assert_eq!(to_utf16(text).as_slice(), wide.as_slice());
    }
}
