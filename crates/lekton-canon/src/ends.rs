//! Stretches of a buffer, given by their ends.

use alloc::vec::Vec;
use core::ops::Range;

/// Where each stretch of a buffer ends. The first starts at 0, and each other one where the one before it ends.
#[derive(Clone, Debug)]
pub(crate) struct Ends(Vec<usize>);

impl Ends {
    /// No stretch yet, with room for so many.
    pub(crate) fn with_capacity(count: usize) -> Ends {
        Ends(Vec::with_capacity(count))
    }

    /// Adds the stretch that goes up to `end`.
    pub(crate) fn push(&mut self, end: usize) {
        self.0.push(end);
    }

    /// The stretch at a place, or `None` if there are not so many.
    pub(crate) fn range(&self, place: usize) -> Option<Range<usize>> {
        let start = match place.checked_sub(1) {
            Some(before) => *self.0.get(before)?,
            None => 0,
        };
        Some(start..*self.0.get(place)?)
    }
}

#[cfg(test)]
mod tests;
