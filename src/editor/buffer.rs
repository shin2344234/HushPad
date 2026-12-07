//! The text store for the new editor. Note text lives in one zero-filled
//! allocation, and any allocation that stops being used is overwritten
//! before it is released, so growing or shrinking leaves no stale copy. Each
//! allocation is also excluded from Windows Error Reporting dumps while it lives.

use std::ops::Range;

use windows::Win32::System::ErrorReporting::{WerRegisterExcludedMemoryBlock, WerUnregisterExcludedMemoryBlock};
use zeroize::Zeroize;

const MIN_CAPACITY: usize = 64;

/// UTF-8 text. `bytes` is always fully allocated and zero beyond `len`.
pub struct Buffer {
    bytes: Vec<u8>,
    len: usize,
}

impl Buffer {
    pub fn new() -> Self {
        let bytes = vec![0; MIN_CAPACITY];
        exclude(&bytes);
        Buffer { bytes, len: 0 }
    }

    pub fn from_str(text: &str) -> Self {
        let mut b = Buffer::new();
        b.insert(0, text);
        b
    }

    pub fn as_str(&self) -> &str {
        // SAFETY: `len` only ever covers whole UTF-8 text. `insert` copies a
        // &str, and `delete` panics unless both ends are char boundaries.
        unsafe { std::str::from_utf8_unchecked(&self.bytes[..self.len]) }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    #[cfg(test)]
    pub fn capacity(&self) -> usize {
        self.bytes.len()
    }

    /// Insert `text` at byte offset `at`, which must be a char boundary.
    pub fn insert(&mut self, at: usize, text: &str) {
        assert!(self.as_str().is_char_boundary(at), "insert at {at} is not a char boundary");
        let new_len = self.len + text.len();
        self.reserve(new_len);
        self.bytes.copy_within(at..self.len, at + text.len());
        self.bytes[at..at + text.len()].copy_from_slice(text.as_bytes());
        self.len = new_len;
    }

    /// Remove a byte range whose ends are char boundaries.
    pub fn delete(&mut self, range: Range<usize>) {
        let s = self.as_str();
        assert!(
            range.start <= range.end && s.is_char_boundary(range.start) && s.is_char_boundary(range.end),
            "delete {range:?} is not on char boundaries"
        );
        let old_len = self.len;
        self.bytes.copy_within(range.end..old_len, range.start);
        self.len = old_len - (range.end - range.start);
        self.bytes[self.len..old_len].zeroize();
        self.shrink_if_sparse();
    }

    pub fn clear(&mut self) {
        self.bytes[..self.len].zeroize();
        self.len = 0;
        self.shrink_if_sparse();
    }

    /// Make room for `needed` bytes, moving to a new allocation if it does not fit.
    fn reserve(&mut self, needed: usize) {
        if needed > self.bytes.len() {
            self.move_to(needed.max(self.bytes.len() * 2));
        }
    }

    /// Move to a quarter-full buffer's half size so a long note that was
    /// mostly deleted does not keep a large allocation.
    fn shrink_if_sparse(&mut self) {
        let cap = self.bytes.len();
        if cap > MIN_CAPACITY && self.len <= cap / 4 {
            self.move_to((cap / 2).max(MIN_CAPACITY));
        }
    }

    fn move_to(&mut self, capacity: usize) {
        let mut new = vec![0; capacity];
        new[..self.len].copy_from_slice(&self.bytes[..self.len]);
        exclude(&new);
        retire(std::mem::replace(&mut self.bytes, new));
    }
}

impl Default for Buffer {
    fn default() -> Self {
        Buffer::new()
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        retire(std::mem::take(&mut self.bytes));
    }
}

/// Keep an allocation out of Windows Error Reporting dumps. A failed call is
/// ignored: the text stays in a dump, as it did before this call existed.
fn exclude(bytes: &[u8]) {
    #[cfg(test)]
    tests::EXCLUDED.with(|e| e.borrow_mut().push(bytes.as_ptr() as usize));
    // SAFETY: the pointer and length describe a live allocation.
    let _ = unsafe { WerRegisterExcludedMemoryBlock(bytes.as_ptr().cast(), bytes.len() as u32) };
}

/// Take an allocation back out of the excluded set before it is released.
fn include(bytes: &[u8]) {
    #[cfg(test)]
    tests::EXCLUDED.with(|e| e.borrow_mut().retain(|&p| p != bytes.as_ptr() as usize));
    // SAFETY: `exclude` registered this address.
    let _ = unsafe { WerUnregisterExcludedMemoryBlock(bytes.as_ptr().cast()) };
}

/// Overwrite an allocation, then release it.
fn retire(mut bytes: Vec<u8>) {
    include(&bytes);
    bytes.zeroize();
    #[cfg(test)]
    tests::RETIRED.with(|r| {
        // `zeroize` on a Vec clears it and wipes its whole capacity, so
        // read the capacity back through the pointer to prove it.
        let wiped = unsafe { std::slice::from_raw_parts(bytes.as_ptr(), bytes.capacity()) };
        r.borrow_mut().push(wiped.iter().all(|&b| b == 0));
    });
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::cell::RefCell;

    thread_local! {
        /// One entry per released allocation: whether it was all zero.
        pub(crate) static RETIRED: RefCell<Vec<bool>> = const { RefCell::new(Vec::new()) };
    }

    thread_local! {
        /// Start address of every allocation registered and not yet unregistered.
        pub(crate) static EXCLUDED: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
    }

    fn excluded() -> Vec<usize> {
        EXCLUDED.with(|e| e.borrow().clone())
    }

    #[test]
    fn live_allocation_is_excluded_and_released_on_drop() {
        let before = excluded().len();
        let b = Buffer::from_str("secret");
        assert_eq!(excluded().len(), before + 1);
        assert!(excluded().contains(&(b.bytes.as_ptr() as usize)));
        drop(b);
        assert_eq!(excluded().len(), before);
    }

    #[test]
    fn grow_and_shrink_swap_the_excluded_block() {
        let before = excluded().len();
        let mut b = Buffer::from_str("secret");
        b.insert(0, &"x".repeat(500));
        assert_eq!(excluded().len(), before + 1);
        assert!(excluded().contains(&(b.bytes.as_ptr() as usize)));
        b.delete(10..500);
        assert_eq!(excluded().len(), before + 1);
        assert!(excluded().contains(&(b.bytes.as_ptr() as usize)));
        drop(b);
        assert_eq!(excluded().len(), before);
    }

    #[test]
    fn windows_accepts_the_registration() {
        let bytes = vec![0u8; MIN_CAPACITY];
        unsafe {
            WerRegisterExcludedMemoryBlock(bytes.as_ptr().cast(), bytes.len() as u32).unwrap();
            WerUnregisterExcludedMemoryBlock(bytes.as_ptr().cast()).unwrap();
        }
    }

    fn retired() -> Vec<bool> {
        RETIRED.with(|r| std::mem::take(&mut *r.borrow_mut()))
    }

    #[test]
    fn free_wipes_the_allocation() {
        retired();
        let b = Buffer::from_str("secret note text");
        drop(b);
        assert_eq!(retired(), [true]);
    }

    #[test]
    fn grow_wipes_the_old_allocation() {
        retired();
        let mut b = Buffer::from_str("secret");
        let big = "x".repeat(500);
        b.insert(3, &big);
        assert_eq!(b.len(), 506);
        assert!(b.capacity() >= 506);
        assert_eq!(b.as_str(), format!("sec{big}ret"));
        let r = retired();
        assert!(!r.is_empty() && r.iter().all(|&w| w), "{r:?}");
    }

    #[test]
    fn shrink_wipes_the_old_allocation_and_the_vacated_bytes() {
        let mut b = Buffer::from_str(&"y".repeat(1000));
        let cap = b.capacity();
        retired();
        b.delete(10..990);
        assert_eq!(b.as_str(), "y".repeat(20));
        assert!(b.capacity() < cap);
        let r = retired();
        assert!(!r.is_empty() && r.iter().all(|&w| w), "{r:?}");
        assert!(b.bytes[b.len..].iter().all(|&x| x == 0));
    }

    #[test]
    fn delete_without_shrinking_zeroes_the_tail() {
        let mut b = Buffer::from_str("hello world");
        b.delete(5..11);
        assert_eq!(b.as_str(), "hello");
        assert!(b.bytes[5..].iter().all(|&x| x == 0));
    }

    #[test]
    fn edits_keep_utf8_intact() {
        let mut b = Buffer::from_str("a😀b");
        b.insert(5, "ü");
        assert_eq!(b.as_str(), "a😀üb");
        b.delete(1..5);
        assert_eq!(b.as_str(), "aüb");
        b.clear();
        assert_eq!(b.as_str(), "");
        assert!(b.bytes.iter().all(|&x| x == 0));
    }

    #[test]
    #[should_panic]
    fn insert_inside_a_char_panics() {
        Buffer::from_str("😀").insert(1, "x");
    }
}
