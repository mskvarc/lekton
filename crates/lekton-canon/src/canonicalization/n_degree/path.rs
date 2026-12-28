//! The text that an order of related nodes gives.

use crate::{budget::Unfinished, canonicalization::identifier::Identifier, digest::Digest};
use alloc::vec::Vec;
use core::cmp::Ordering;

/// A path that is being written and compared with the best one so far.
#[derive(Debug)]
pub(super) struct Path {
    /// The text so far.
    text: Vec<u8>,
    /// The number of bytes that were compared.
    compared: usize,
    /// How the compared bytes relate to those of the best path.
    standing: Ordering,
}

impl Path {
    /// An empty path.
    pub(super) const fn new() -> Path {
        Path {
            text: Vec::new(),
            compared: 0,
            standing: Ordering::Equal,
        }
    }

    /// Writes an identifier (section 4.8.3, step 5.4.4).
    pub(super) fn push(&mut self, identifier: Identifier) {
        identifier.write(&mut self.text);
    }

    /// Writes an identifier and the hash of its node.
    pub(super) fn push_hash(&mut self, identifier: Identifier, digest: Digest) {
        identifier.write_with_hash(digest, &mut self.text);
    }

    /// Whether the path is greater than the best one, whatever is written next.
    ///
    /// The specification goes on until the path is as long as the best one (section 4.8.3, steps 5.4.4.3 and 5.4.5.5). An
    /// earlier difference decides the comparison as well.
    pub(super) fn is_behind(&mut self, best: &[u8]) -> Result<bool, Unfinished> {
        if self.standing == Ordering::Equal {
            let end = self.text.len().min(best.len());
            let added = self.text.get(self.compared..).ok_or(Unfinished)?;
            self.standing = added.cmp(best.get(self.compared..end).ok_or(Unfinished)?);
            self.compared = self.text.len();
        }
        Ok(self.standing == Ordering::Greater)
    }

    /// The text.
    pub(super) fn into_text(self) -> Vec<u8> {
        self.text
    }
}
