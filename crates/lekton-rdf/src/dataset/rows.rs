//! The rows of a dataset in each order that it keeps.

use crate::{
    Indexes,
    Quad,
    dataset::{order::Order, row::Row},
};
use alloc::{collections::BTreeSet, vec::Vec};
use core::mem;

/// One set of rows for each order. Those that are not kept stay empty, and the others hold the same quads.
#[derive(Clone, Debug, Default)]
pub(crate) struct Rows {
    /// The rows in the order [`Order::Spog`].
    spog: BTreeSet<Row>,
    /// The rows in the order [`Order::Posg`].
    posg: BTreeSet<Row>,
    /// The rows in the order [`Order::Ospg`].
    ospg: BTreeSet<Row>,
    /// The rows in the order [`Order::Gspo`].
    gspo: BTreeSet<Row>,
    /// The rows in the order [`Order::Gpos`].
    gpos: BTreeSet<Row>,
    /// The rows in the order [`Order::Gosp`].
    gosp: BTreeSet<Row>,
}

impl Rows {
    /// The rows in one order.
    pub(crate) const fn get(&self, order: Order) -> &BTreeSet<Row> {
        match order {
            Order::Spog => &self.spog,
            Order::Posg => &self.posg,
            Order::Ospg => &self.ospg,
            Order::Gspo => &self.gspo,
            Order::Gpos => &self.gpos,
            Order::Gosp => &self.gosp,
        }
    }

    /// The rows in each order that is kept.
    fn kept_mut(&mut self, indexes: Indexes) -> impl Iterator<Item = (Order, &mut BTreeSet<Row>)> {
        [
            (Order::Spog, &mut self.spog),
            (Order::Posg, &mut self.posg),
            (Order::Ospg, &mut self.ospg),
            (Order::Gspo, &mut self.gspo),
            (Order::Gpos, &mut self.gpos),
            (Order::Gosp, &mut self.gosp),
        ]
        .into_iter()
        .filter(move |(order, _)| order.is_in(indexes))
    }

    /// Adds a quad to each order that is kept, and says whether it is new.
    pub(crate) fn insert(&mut self, indexes: Indexes, quad: Quad) -> bool {
        self.kept_mut(indexes).all(|(order, rows)| rows.insert(Row::new(order, quad)))
    }

    /// Removes a quad from each order that is kept, and says whether it was there.
    pub(crate) fn remove(&mut self, indexes: Indexes, quad: Quad) -> bool {
        self.kept_mut(indexes).all(|(order, rows)| rows.remove(&Row::new(order, quad)))
    }

    /// Adds many quads to each order that is kept. Sorting them first lets each set be built from end to end.
    pub(crate) fn merge(&mut self, indexes: Indexes, quads: &[Quad]) {
        for (order, rows) in self.kept_mut(indexes) {
            let mut added: Vec<Row> = quads.iter().map(|quad| Row::new(order, *quad)).collect();
            added.sort_unstable();
            rows.append(&mut BTreeSet::from_iter(added));
        }
    }

    /// Builds each order anew with no more room than its rows need.
    pub(crate) fn pack(&mut self, indexes: Indexes) {
        for (_, rows) in self.kept_mut(indexes) {
            *rows = mem::take(rows).into_iter().collect();
        }
    }

    /// Keeps the quads that `is_kept` accepts, in one pass over each order.
    pub(crate) fn retain(&mut self, indexes: Indexes, is_kept: impl Fn(Quad) -> bool) {
        for (order, rows) in self.kept_mut(indexes) {
            rows.retain(|row| row.quad(order).is_some_and(&is_kept));
        }
    }
}
