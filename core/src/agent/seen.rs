//! Only the parts returned to the model count towards reading a file.
use sha2::{Digest, Sha256};
use std::ops::Range;

#[derive(Default)]
pub(super) struct Seen {
    revision: [u8; 32],
    parts: Vec<Range<usize>>,
    complete: Option<i64>,
}

impl Seen {
    fn revision(words: &str) -> [u8; 32] {
        Sha256::digest(words.as_bytes()).into()
    }

    pub fn read(&mut self, words: &str, part: Range<usize>, round: i64) {
        let revision = Self::revision(words);
        if revision != self.revision {
            *self = Self { revision, ..Self::default() };
        }
        if part.is_empty() || self.complete.is_some() {
            return;
        }
        self.parts.push(part);
        self.parts.sort_unstable_by_key(|r| r.start);
        let mut end = 0;
        for r in &self.parts {
            if r.start > end {
                return;
            }
            end = end.max(r.end);
        }
        if end == words.len() {
            self.complete = Some(round);
            self.parts.clear();
        }
    }

    pub fn written(words: &str) -> Self {
        Self { revision: Self::revision(words), complete: Some(-1), parts: vec![] }
    }

    pub fn knows(&self, words: &str, round: i64) -> bool {
        // Calls requested together cannot have seen each other's results.
        self.complete.is_some_and(|when| when < round) && self.revision == Self::revision(words)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::text::part;

    #[test]
    fn coverage_requires_every_character_of_one_revision() {
        let mut seen = Seen::default();
        let words = "aé文z\n\nfinal\n";
        let read = |line, at, room| part("test", words, Some(line), Some(at), Some(1), room).unwrap().range;
        seen.read(words, read(1, 200, 8), 1);
        seen.read(words, read(3, 1, 20), 1);
        seen.read(words, read(2, 1, 4), 1);
        seen.read(words, read(1, 1, 4), 1);
        seen.read(words, read(1, 4, 4), 1);
        assert!(!seen.knows(words, 2));
        seen.read(words, read(1, 2, 5), 2);
        assert!(!seen.knows(words, 2));
        assert!(seen.knows(words, 3));
        let changed = "aé文x\n\nfinal\n";
        assert!(!seen.knows(changed, 3));
        seen.read(changed, read(3, 1, 20), 3);
        seen.read(words, read(1, 1, 20), 4);
        assert!(!seen.knows(words, 5));
    }
}
