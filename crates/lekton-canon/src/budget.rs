//! How much work a canonicalization may still do.

use core::fmt;

/// What a canonicalization may cost.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Limit {
    /// A fixed number of steps, and some more for each use of a blank node.
    Default,
    /// So many steps.
    Steps(u64),
}

/// The steps that every canonicalization gets by default. They bound the time for a small dataset, however it is made.
const DEFAULT_STEPS: u64 = 16_000_000;

/// The steps that a canonicalization gets by default for each use of a blank node in a statement. Large datasets with many
/// small groups of look-alike nodes need about as many.
const DEFAULT_STEPS_PER_MENTION: u64 = 20;

/// The bytes that are hashed in one step, which is the block of SHA-256.
const BYTES_PER_STEP: usize = 64;

/// The numbers of blank nodes that are written or taken back in one step.
const NUMBERS_PER_STEP: usize = 64;

/// The steps that a canonicalization may take and those that are left.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Budget {
    /// The number of steps that it may take.
    granted: u64,
    /// The number of steps that are left, or `None` once more were asked for.
    left: Option<u64>,
}

/// The canonicalization ended without a result.
///
/// Either the budget ran out, which [`Budget::exceeded`] tells, or a number was in no list that should hold it. The second is
/// a defect of this crate, which can cost a result in this way and never gives a wrong one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Unfinished;

/// A text could not be written, which happens only if it names a blank node that has no number.
impl From<fmt::Error> for Unfinished {
    fn from(_: fmt::Error) -> Unfinished {
        Unfinished
    }
}

impl Limit {
    /// The steps for a dataset with so many uses of blank nodes.
    pub(crate) const fn steps(self, mention_count: usize) -> u64 {
        match self {
            Limit::Default => (mention_count as u64).saturating_mul(DEFAULT_STEPS_PER_MENTION).saturating_add(DEFAULT_STEPS),
            Limit::Steps(steps) => steps,
        }
    }
}

impl Budget {
    /// A budget of so many steps.
    pub(crate) const fn new(steps: u64) -> Budget {
        Budget {
            granted: steps,
            left: Some(steps),
        }
    }

    /// Takes steps away, or refuses if fewer are left. Once it refused, it refuses every further step.
    pub(crate) fn spend(&mut self, steps: usize) -> Result<(), Unfinished> {
        self.left = self.left.and_then(|left| left.checked_sub(steps as u64));
        if self.left.is_some() { Ok(()) } else { Err(Unfinished) }
    }

    /// The number of steps that were granted, if they were too few.
    pub(crate) const fn exceeded(&self) -> Option<u64> {
        if self.left.is_none() { Some(self.granted) } else { None }
    }

    /// Takes away the steps for hashing a text of this many bytes.
    pub(crate) fn spend_on_hash(&mut self, bytes: usize) -> Result<(), Unfinished> {
        self.spend(1 + bytes / BYTES_PER_STEP)
    }

    /// Takes away the steps for numbering this many nodes at once.
    pub(crate) fn spend_on_numbers(&mut self, count: usize) -> Result<(), Unfinished> {
        self.spend(1 + count / NUMBERS_PER_STEP)
    }
}

#[cfg(test)]
mod tests;
