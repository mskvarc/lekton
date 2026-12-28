//! Which ids a dictionary gives to its terms.

use crate::{TermId, TermKind};
#[cfg(feature = "std")]
use std::hash::{BuildHasher, RandomState};

/// The ids of one dictionary, which are numbers side by side from a start that the dictionary has for itself.
///
/// The terms of each kind are numbered in the order they were added. With starts that differ, an id of another dictionary
/// most likely lies outside the ids given here, so using it is noticed. The order of the ids does not depend on the start,
/// and neither does anything that is written.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Numbering {
    /// The index of the first term of each kind. The indexes below it include those of the built-in IRIs.
    start: u32,
}

impl Numbering {
    /// How many starts there are. Half of all indexes can be passed over, and the other half is left for terms.
    const STARTS: u32 = TermId::INDEX_LIMIT / 2;

    /// The number of terms of a kind that have an id whatever the start is.
    pub(crate) const MOST_TERMS: u32 = TermId::INDEX_LIMIT - TermId::VOCABULARY_LIMIT - Numbering::STARTS;

    /// The ids behind those of the built-in IRIs, after another `skipped` of them. Numbers of [`STARTS`](Numbering::STARTS)
    /// and more begin again at 0.
    pub(crate) const fn after(skipped: u32) -> Numbering {
        Numbering {
            start: TermId::VOCABULARY_LIMIT + skipped % Numbering::STARTS,
        }
    }

    /// The id of the term of a kind that was added after `number` others, or `None` if there is no id left.
    pub(crate) const fn id(self, kind: TermKind, number: u32) -> Option<TermId> {
        match self.start.checked_add(number) {
            Some(index) => TermId::new(kind, index),
            None => None,
        }
    }

    /// How many terms of its kind were added before the one with this id, if it is an id of this dictionary. For a built-in IRI
    /// and for an id below the start it is `None`.
    pub(crate) const fn number(self, id: TermId) -> Option<u32> {
        id.index().checked_sub(self.start)
    }
}

/// A start from the randomness of the operating system. Where a target has none, the standard library still gives each call on
/// a thread another one.
#[cfg(feature = "std")]
impl Default for Numbering {
    fn default() -> Numbering {
        let [first, second, third, fourth, ..] = RandomState::new().hash_one(0_u8).to_le_bytes();
        Numbering::after(u32::from_le_bytes([first, second, third, fourth]))
    }
}

/// The same start for every dictionary, because `core` has nothing to tell two of them apart.
#[cfg(not(feature = "std"))]
impl Default for Numbering {
    fn default() -> Numbering {
        Numbering::after(0)
    }
}

#[cfg(test)]
mod tests;
