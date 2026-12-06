//! Undo and redo for one note (F31, P9.2). Each tab's `Document` owns one
//! `History`, so tabs never share steps. A step is a list of splices. Typing
//! joins the step before it while the caret stays where that step ended, and
//! a word with the spaces after it is one step. History keeps about 100 steps.
//!
//! Every text copy in a step lives in a `Buffer`, which overwrites an
//! allocation before it releases it, whether the step is dropped, trimmed off
//! the old end, or grows while typing joins it.

// Nothing calls this until the editor control is switched on (HP-32).
#![allow(dead_code)]

use std::collections::VecDeque;

use zeroize::Zeroizing;

use super::buffer::Buffer;

/// The most steps kept. The oldest goes first.
pub const MAX_STEPS: usize = 100;

/// One splice: at byte `at`, `old` was replaced by `new`.
pub struct Edit {
    pub at: usize,
    pub old: Buffer,
    pub new: Buffer,
}

impl Edit {
    pub fn insert(at: usize, text: &str) -> Self {
        Edit { at, old: Buffer::new(), new: Buffer::from_str(text) }
    }

    pub fn remove(at: usize, text: &str) -> Self {
        Edit { at, old: Buffer::from_str(text), new: Buffer::new() }
    }
}

/// What made a step. Only single typed or deleted runs join the step before.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    Type,
    Back,
    Forward,
    Other,
}

/// One undoable step. `before` and `after` are the caret's byte offsets.
pub struct Step {
    pub edits: Vec<Edit>,
    pub before: usize,
    pub after: usize,
    kind: Kind,
}

#[derive(Default)]
pub struct History {
    undo: VecDeque<Step>,
    redo: Vec<Step>,
}

fn blank(c: Option<char>) -> bool {
    c.is_some_and(char::is_whitespace)
}

impl History {
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn len(&self) -> usize {
        self.undo.len()
    }

    /// Records a new edit. This ends the redo line.
    pub fn record(&mut self, kind: Kind, mut edits: Vec<Edit>, before: usize, after: usize) {
        self.redo.clear();
        if kind != Kind::Other
            && edits.len() == 1
            && let Some(top) = self.undo.back_mut()
            && top.kind == kind
            && top.edits.len() == 1
            && Self::join(top, &mut edits[0], after)
        {
            return;
        }
        self.undo.push_back(Step { edits, before, after, kind });
        if self.undo.len() > MAX_STEPS {
            self.undo.pop_front();
        }
    }

    /// Folds `e` into `top` when it continues the same run. Returns whether it did.
    fn join(top: &mut Step, e: &mut Edit, after: usize) -> bool {
        let t = &mut top.edits[0];
        match top.kind {
            Kind::Type => {
                // A word and the spaces after it are one step. A letter after spaces starts the next.
                let ends_blank = blank(t.new.as_str().chars().next_back());
                let starts_blank = blank(e.new.as_str().chars().next());
                if top.after != e.at || (ends_blank && !starts_blank) {
                    return false;
                }
                let end = t.new.len();
                t.new.insert(end, e.new.as_str());
                top.after = after;
                true
            }
            Kind::Back => {
                if e.at + e.old.len() != t.at || blank(e.old.as_str().chars().next()) != blank(t.old.as_str().chars().next()) {
                    return false;
                }
                t.old.insert(0, e.old.as_str());
                t.at = e.at;
                top.after = after;
                true
            }
            Kind::Forward => {
                if e.at != t.at || blank(e.old.as_str().chars().next()) != blank(t.old.as_str().chars().next()) {
                    return false;
                }
                let end = t.old.len();
                t.old.insert(end, e.old.as_str());
                true
            }
            Kind::Other => false,
        }
    }

    /// Takes the newest step off for undoing. Hand it back with `done_undo`.
    pub fn take_undo(&mut self) -> Option<Step> {
        self.undo.pop_back()
    }

    pub fn done_undo(&mut self, step: Step) {
        self.redo.push(step);
    }

    pub fn take_redo(&mut self) -> Option<Step> {
        self.redo.pop()
    }

    pub fn done_redo(&mut self, step: Step) {
        self.undo.push_back(step);
    }

    /// Drops every step. Each buffer is overwritten as it goes.
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

/// A history sealed under the vault key. The bytes are ciphertext only, held in memory across a
/// lock and never written anywhere, so quitting drops them.
pub struct Sealed(Vec<u8>);

impl Sealed {
    pub fn len(&self) -> usize {
        self.0.len()
    }
}

fn put(out: &mut Vec<u8>, n: usize) {
    out.extend_from_slice(&(n as u64).to_le_bytes());
}

fn put_text(out: &mut Vec<u8>, b: &Buffer) {
    put(out, b.len());
    out.extend_from_slice(b.as_str().as_bytes());
}

fn step_len(s: &Step) -> usize {
    25 + s.edits.iter().map(|e| 24 + e.old.len() + e.new.len()).sum::<usize>()
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let (head, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(head)
    }

    fn num(&mut self) -> Option<usize> {
        let b: [u8; 8] = self.take(8)?.try_into().ok()?;
        usize::try_from(u64::from_le_bytes(b)).ok()
    }

    fn text(&mut self) -> Option<Buffer> {
        let n = self.num()?;
        Some(Buffer::from_str(std::str::from_utf8(self.take(n)?).ok()?))
    }

    fn step(&mut self) -> Option<Step> {
        let before = self.num()?;
        let after = self.num()?;
        let kind = match self.take(1)?[0] {
            0 => Kind::Type,
            1 => Kind::Back,
            2 => Kind::Forward,
            _ => Kind::Other,
        };
        let n = self.num()?;
        let mut edits = Vec::new();
        for _ in 0..n {
            let at = self.num()?;
            let old = self.text()?;
            let new = self.text()?;
            edits.push(Edit { at, old, new });
        }
        Some(Step { edits, before, after, kind })
    }

    fn steps(&mut self) -> Option<Vec<Step>> {
        let n = self.num()?;
        let mut v = Vec::new();
        for _ in 0..n {
            v.push(self.step()?);
        }
        Some(v)
    }
}

impl History {
    /// Encodes every step, hands the bytes to `seal`, then drops the plaintext steps. Returns None
    /// when there is nothing to keep. The encoded copy is one exact-size allocation that is wiped
    /// when it goes out of scope.
    pub fn seal(&mut self, seal: impl FnOnce(&[u8]) -> Vec<u8>) -> Option<Sealed> {
        if self.undo.is_empty() && self.redo.is_empty() {
            return None;
        }
        let size = 16 + self.undo.iter().chain(&self.redo).map(step_len).sum::<usize>();
        let mut plain = Zeroizing::new(Vec::with_capacity(size));
        for list in [self.undo.iter().collect::<Vec<_>>(), self.redo.iter().collect()] {
            put(&mut plain, list.len());
            for s in list {
                put(&mut plain, s.before);
                put(&mut plain, s.after);
                plain.push(s.kind as u8);
                put(&mut plain, s.edits.len());
                for e in &s.edits {
                    put(&mut plain, e.at);
                    put_text(&mut plain, &e.old);
                    put_text(&mut plain, &e.new);
                }
            }
        }
        let sealed = seal(&plain);
        self.clear();
        Some(Sealed(sealed))
    }

    /// Opens a sealed history. A history that does not open, wrong key or damaged bytes, comes back
    /// empty, so the note edits normally and Ctrl+Z has nothing to undo.
    pub fn open(sealed: Sealed, open: impl FnOnce(&[u8]) -> Option<Zeroizing<Vec<u8>>>) -> History {
        let Some(plain) = open(&sealed.0) else { return History::default() };
        let mut r = Reader(&plain);
        let (Some(undo), Some(redo)) = (r.steps(), r.steps()) else { return History::default() };
        History { undo: undo.into(), redo }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::buffer::tests::RETIRED;

    fn ins(h: &mut History, at: usize, s: &str) {
        h.record(Kind::Type, vec![Edit::insert(at, s)], at, at + s.len());
    }

    #[test]
    fn typing_groups_a_word_with_the_spaces_after_it() {
        let mut h = History::default();
        let mut at = 0;
        for c in "ab cd  e".chars() {
            let s = c.to_string();
            ins(&mut h, at, &s);
            at += 1;
        }
        let texts: Vec<String> = h.undo.iter().map(|s| s.edits[0].new.as_str().to_owned()).collect();
        assert_eq!(texts, ["ab ", "cd  ", "e"]);
    }

    #[test]
    fn a_jump_of_the_caret_starts_a_new_step() {
        let mut h = History::default();
        ins(&mut h, 0, "a");
        ins(&mut h, 5, "b");
        assert_eq!(h.len(), 2);
    }

    #[test]
    fn backspaces_and_deletes_group_by_run() {
        let mut h = History::default();
        // "abc" deleted backward from offset 3.
        h.record(Kind::Back, vec![Edit::remove(2, "c")], 3, 2);
        h.record(Kind::Back, vec![Edit::remove(1, "b")], 2, 1);
        assert_eq!(h.len(), 1);
        assert_eq!(h.undo[0].edits[0].old.as_str(), "bc");
        assert_eq!((h.undo[0].edits[0].at, h.undo[0].before, h.undo[0].after), (1, 3, 1));
        let mut f = History::default();
        f.record(Kind::Forward, vec![Edit::remove(4, "x")], 4, 4);
        f.record(Kind::Forward, vec![Edit::remove(4, "y")], 4, 4);
        assert_eq!(f.len(), 1);
        assert_eq!(f.undo[0].edits[0].old.as_str(), "xy");
    }

    #[test]
    fn the_history_keeps_about_100_steps_and_a_new_edit_ends_redo() {
        let mut h = History::default();
        for i in 0..150 {
            h.record(Kind::Other, vec![Edit::insert(i, "x")], i, i + 1);
        }
        assert_eq!(h.len(), MAX_STEPS);
        let s = h.take_undo().unwrap();
        h.done_undo(s);
        assert!(h.can_redo());
        ins(&mut h, 0, "z");
        assert!(!h.can_redo());
    }

    #[test]
    fn dropped_trimmed_and_grown_text_is_overwritten_before_it_is_freed() {
        RETIRED.with(|r| r.borrow_mut().clear());
        let mut h = History::default();
        // A long typed run grows one buffer past its first allocation.
        let mut at = 0;
        for _ in 0..200 {
            ins(&mut h, at, "q");
            at += 1;
        }
        for i in 0..MAX_STEPS + 5 {
            h.record(Kind::Other, vec![Edit::insert(i, "secret")], i, i + 6);
        }
        h.clear();
        let r = RETIRED.with(|r| std::mem::take(&mut *r.borrow_mut()));
        assert!(r.len() > MAX_STEPS, "{}", r.len());
        assert!(r.iter().all(|&w| w), "an undo buffer was freed unwiped");
    }

    /// A stand-in cipher for the tests: reversible, and it leaves no plaintext run.
    fn xor(b: &[u8], k: u8) -> Vec<u8> {
        b.iter().map(|x| x ^ k).collect()
    }

    #[test]
    fn a_sealed_history_opens_with_its_steps_and_its_redo_line() {
        let mut h = History::default();
        ins(&mut h, 0, "hello ");
        ins(&mut h, 6, "wor\u{e9}ld");
        h.record(Kind::Back, vec![Edit::remove(1, "e")], 2, 1);
        h.record(Kind::Other, vec![Edit::remove(0, "h"), Edit::insert(0, "J")], 0, 1);
        let s = h.take_undo().unwrap();
        h.done_undo(s);
        let (steps, redo) = (h.len(), h.can_redo());
        let sealed = h.seal(|p| xor(p, 7)).unwrap();
        assert!(!h.can_undo() && !h.can_redo());
        let mut back = History::open(sealed, |c| Some(Zeroizing::new(xor(c, 7))));
        assert_eq!((back.len(), back.can_redo()), (steps, redo));
        let s = back.take_redo().unwrap();
        assert_eq!((s.edits[1].new.as_str(), s.before, s.after), ("J", 0, 1));
        back.done_redo(s);
        let s = back.take_undo().unwrap();
        assert_eq!((s.edits[0].old.as_str(), s.kind == Kind::Other), ("h", true));
        back.done_undo(s);
        let s = back.take_undo().unwrap();
        assert_eq!(s.edits[0].old.as_str(), "e");
        let s = back.take_undo().unwrap();
        assert_eq!(s.edits[0].new.as_str(), "wor\u{e9}ld");
    }

    #[test]
    fn sealing_wipes_the_plaintext_steps_and_the_ciphertext_has_no_readable_text() {
        RETIRED.with(|r| r.borrow_mut().clear());
        let mut h = History::default();
        h.record(Kind::Other, vec![Edit::insert(0, "correct horse battery")], 0, 21);
        let sealed = h.seal(|p| xor(p, 0x5a)).unwrap();
        assert!(!sealed.0.windows(7).any(|w| w == b"correct"));
        let r = RETIRED.with(|r| std::mem::take(&mut *r.borrow_mut()));
        assert!(!r.is_empty() && r.iter().all(|&w| w), "a step buffer was freed unwiped");
        assert!(History::default().seal(|p| p.to_vec()).is_none());
    }

    #[test]
    fn a_history_that_fails_to_open_comes_back_empty() {
        let mut h = History::default();
        ins(&mut h, 0, "a");
        let sealed = h.seal(|p| p.to_vec()).unwrap();
        assert!(!History::open(sealed, |_| None).can_undo());
        let mut h = History::default();
        ins(&mut h, 0, "a");
        let sealed = h.seal(|p| p.to_vec()).unwrap();
        let cut = |c: &[u8]| Some(Zeroizing::new(c[..c.len() - 3].to_vec()));
        assert!(!History::open(sealed, cut).can_undo());
    }
}
