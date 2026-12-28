//! Counts what queries read, so that tests can check their cost without a clock.

use crate::dataset::row::Row;
use core::cell::Cell;
use std::thread_local;

/// What was read.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct Tally {
    /// The rows that were looked at.
    pub(crate) rows: usize,
    /// The times that a place was searched from the root of a tree.
    pub(crate) searches: usize,
}

thread_local! {
    /// What this thread has read so far.
    static READ: Cell<Tally> = const { Cell::new(Tally { rows: 0, searches: 0 }) };
}

/// Counts a row, if there was one.
pub(crate) fn add_row(row: Option<Row>) {
    let read = READ.get();
    READ.set(Tally {
        rows: read.rows + usize::from(row.is_some()),
        ..read
    });
}

/// Counts a search.
pub(crate) fn add_search() {
    let read = READ.get();
    READ.set(Tally {
        searches: read.searches + 1,
        ..read
    });
}

/// What `query` gives, and what it read for that.
pub(crate) fn measure<T>(query: impl FnOnce() -> T) -> (T, Tally) {
    let before = READ.get();
    let result = query();
    let after = READ.get();
    let read = Tally {
        rows: after.rows - before.rows,
        searches: after.searches - before.searches,
    };
    (result, read)
}
