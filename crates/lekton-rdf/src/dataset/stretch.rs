//! Rows that lie side by side in one order.

use crate::dataset::{order::Order, row::Row, rows::Rows};
use alloc::collections::{BTreeSet, btree_set};
use core::ops::Bound::{Excluded, Included};

/// The rows of one order from a lowest to a highest one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Stretch {
    /// The order of the rows.
    pub(crate) order: Order,
    /// The lowest row.
    pub(crate) low: Row,
    /// The highest row.
    pub(crate) high: Row,
    /// If rows with equal wanted terms are side by side, the number of first parts that such rows share.
    pub(crate) group_depth: Option<usize>,
}

impl Stretch {
    /// Whether no row can lie outside.
    pub(crate) fn is_everything(&self) -> bool {
        let lowest = Row::from_parts([0; 4]);
        self.low == lowest && self.high == lowest.last_with_same(0)
    }
}

/// How many rows are read in the time that one search from the root takes. A search has to save more than these.
pub(crate) const NEAR_ROWS: usize = 16;

/// Reads the rows of a stretch from the lowest on.
#[derive(Clone)]
pub(crate) struct Reader<'a> {
    /// Every row in the order.
    rows: &'a BTreeSet<Row>,
    /// The rows that are left.
    left: btree_set::Range<'a, Row>,
    /// The highest row of the stretch.
    high: Row,
}

impl<'a> Reader<'a> {
    /// Finds the start of a stretch.
    pub(crate) fn new(rows: &'a Rows, stretch: Stretch) -> Reader<'a> {
        #[cfg(test)]
        tally::add_search();
        let rows = rows.get(stretch.order);
        Reader {
            rows,
            left: rows.range(stretch.low..=stretch.high),
            high: stretch.high,
        }
    }

    /// Reads no row.
    pub(crate) fn empty(rows: &'a Rows, order: Order) -> Reader<'a> {
        Reader {
            rows: rows.get(order),
            left: btree_set::Range::default(),
            high: Row::from_parts([0; 4]),
        }
    }

    /// Goes on behind the row `last`, which is not below the one read before.
    pub(crate) fn jump_behind(&mut self, last: Row) {
        for _ in 0..NEAR_ROWS {
            let from_here = self.left.clone();
            match self.next() {
                Some(row) if row <= last => {}
                Some(_) => {
                    self.left = from_here;
                    return;
                }
                None => return,
            }
        }
        self.left = if last < self.high {
            #[cfg(test)]
            tally::add_search();
            self.rows.range((Excluded(last), Included(self.high)))
        } else {
            btree_set::Range::default()
        };
    }
}

impl Iterator for Reader<'_> {
    type Item = Row;

    fn next(&mut self) -> Option<Row> {
        let row = self.left.next().copied();
        #[cfg(test)]
        tally::add_row(row);
        row
    }
}

#[cfg(test)]
pub(crate) mod tally;
#[cfg(test)]
mod tests;
