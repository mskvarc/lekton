//! How much work a comparison may still do.

/// What a comparison may cost.
#[derive(Clone, Copy, Debug)]
pub(super) enum Limit {
    /// More steps than datasets of this size need whose nodes are not made to look alike.
    Default,
    /// So many steps.
    Steps(u64),
    /// Any number of steps.
    None,
}

/// The steps that every comparison gets by default.
const DEFAULT_STEPS: u64 = 100_000_000;

/// The steps that a comparison gets by default for each use of a blank node, which is a position of a statement that holds
/// one. Chains, trees, grids, random links and equal components need 25 to 50.
pub(super) const DEFAULT_STEPS_PER_USE: u64 = 70;

/// The steps that a comparison may take and those that it took.
///
/// A step is one edge, node or statement that is looked at, moved or put into a list. Every loop of a comparison takes a step
/// for each of its rounds, so the time and the memory of a comparison grow no faster than the steps and the input.
/// Sorting takes one step for each item. The numbers of nodes have 32 bits, so an item is compared with a few dozen others
/// at most.
#[derive(Clone, Copy, Debug)]
pub(super) struct Budget {
    /// The number of steps that it may take, or `None` for any number.
    granted: Option<u64>,
    /// The number of steps that it took, with those that were refused.
    taken: u64,
}

/// The comparison ended before the answer was certain.
///
/// Either the budget ran out, which [`Budget::exceeded`] tells, or a dataset is too large to number its parts, or a number was
/// in no table that should hold it. The last is a defect of this crate, which can cost an answer in this way and never gives
/// a wrong one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Unfinished;

impl Budget {
    /// The budget for datasets that each use blank nodes so many times.
    pub(super) const fn new(limit: Limit, use_count: usize) -> Budget {
        let granted = match limit {
            Limit::Default => Some((use_count as u64).saturating_mul(DEFAULT_STEPS_PER_USE).saturating_add(DEFAULT_STEPS)),
            Limit::Steps(steps) => Some(steps),
            Limit::None => None,
        };
        Budget { granted, taken: 0 }
    }

    /// Takes steps, or refuses if there are fewer left. Once it refused, it refuses every further step.
    pub(super) const fn spend(&mut self, steps: usize) -> Result<(), Unfinished> {
        self.taken = self.taken.saturating_add(steps as u64);
        match self.exceeded() {
            Some(_) => Err(Unfinished),
            None => Ok(()),
        }
    }

    /// The number of steps that were granted, if they were too few.
    pub(super) const fn exceeded(&self) -> Option<u64> {
        match self.granted {
            Some(granted) if granted < self.taken => Some(granted),
            Some(_) | None => None,
        }
    }

    /// The number of steps that were taken.
    #[cfg(test)]
    pub(super) const fn taken(&self) -> u64 {
        self.taken
    }
}
