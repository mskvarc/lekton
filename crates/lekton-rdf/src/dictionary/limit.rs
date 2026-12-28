//! How much a dictionary can hold.

use crate::{
    TermError,
    dictionary::{growth::MOST_BYTES, numbering::Numbering},
};

/// The most that one store of texts takes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Limit {
    /// The number of terms.
    terms: u32,
    /// The number of bytes of all texts together.
    bytes: usize,
}

/// There is no room for another term or for its text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Full;

impl Full {
    /// The error for the caller of the dictionary.
    pub(super) const fn error(self) -> TermError {
        let Full = self;
        TermError::capacity()
    }
}

/// [`Limit::MOST`].
impl Default for Limit {
    fn default() -> Limit {
        Limit::MOST
    }
}

impl Limit {
    /// What the ids and the offsets of texts can count. Where a pointer has 32 bits, a buffer ends before the offsets do.
    pub(crate) const MOST: Limit = Limit {
        terms: Numbering::MOST_TERMS,
        bytes: if MOST_BYTES < u32::MAX as usize { MOST_BYTES } else { u32::MAX as usize },
    };

    /// A limit that a test can reach.
    #[cfg(test)]
    pub(crate) const fn new(terms: u32, bytes: usize) -> Limit {
        Limit { terms, bytes }
    }

    /// The index of the term that follows `count` others.
    pub(crate) fn next_index(self, count: usize) -> Result<u32, Full> {
        u32::try_from(count).ok().filter(|index| *index < self.terms).ok_or(Full)
    }

    /// Whether `added` more terms fit behind `count` others.
    pub(crate) fn check_room(self, count: u32, added: u32) -> Result<(), Full> {
        count.checked_add(added).filter(|count| *count <= self.terms).map(|_| ()).ok_or(Full)
    }

    /// Where a text of `length` bytes ends that starts at `start`.
    pub(crate) fn end_of_text(self, start: usize, length: usize) -> Result<u32, Full> {
        let end = start.checked_add(length).filter(|end| *end <= self.bytes);
        end.and_then(|end| u32::try_from(end).ok()).ok_or(Full)
    }
}
