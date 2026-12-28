//! The two datasets of a comparison.

/// One of the two datasets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Side {
    /// The one that a mapping starts at.
    First,
    /// The one that a mapping leads to.
    Second,
}

impl Side {
    /// Both, in the order of the arguments.
    pub(super) const BOTH: [Side; 2] = [Side::First, Side::Second];
}

/// The same thing of each dataset.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub(super) struct Sides<T> {
    /// That of the first dataset.
    pub(super) first: T,
    /// That of the second dataset.
    pub(super) second: T,
}

impl<T> Sides<T> {
    /// That of one dataset.
    pub(super) const fn of(&self, side: Side) -> &T {
        match side {
            Side::First => &self.first,
            Side::Second => &self.second,
        }
    }

    /// That of one dataset, to be changed.
    pub(super) const fn of_mut(&mut self, side: Side) -> &mut T {
        match side {
            Side::First => &mut self.first,
            Side::Second => &mut self.second,
        }
    }

    /// Makes the same thing of each dataset.
    pub(super) fn try_map<U, E>(&self, mut make: impl FnMut(&T) -> Result<U, E>) -> Result<Sides<U>, E> {
        Ok(Sides {
            first: make(&self.first)?,
            second: make(&self.second)?,
        })
    }
}
