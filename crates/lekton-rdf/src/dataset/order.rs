//! The orders that rows can be kept in.

use crate::{
    Indexes,
    Position::{self, Graph, Object, Predicate, Subject},
};

/// One order of the positions of a quad. Rows in an order answer the patterns that fix its first positions.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Order {
    /// Subject, predicate, object, graph.
    Spog,
    /// Predicate, object, subject, graph.
    Posg,
    /// Object, subject, predicate, graph.
    Ospg,
    /// Graph, subject, predicate, object.
    Gspo,
    /// Graph, predicate, object, subject.
    Gpos,
    /// Graph, object, subject, predicate.
    Gosp,
}

impl Order {
    /// Every order.
    pub(crate) const ALL: [Order; 6] = [Order::Spog, Order::Posg, Order::Ospg, Order::Gspo, Order::Gpos, Order::Gosp];

    /// The orders that end with the graph. An earlier one is preferred where two serve a query equally well.
    pub(crate) const GRAPH_LAST: [Order; 3] = [Order::Spog, Order::Posg, Order::Ospg];

    /// The orders that start with the graph. An earlier one is preferred where two serve a query equally well.
    pub(crate) const GRAPH_FIRST: [Order; 3] = [Order::Gspo, Order::Gpos, Order::Gosp];

    /// Whether a dataset with these indexes keeps this order.
    pub(crate) const fn is_in(self, indexes: Indexes) -> bool {
        indexes.contains(match self {
            Order::Spog => Indexes::SPOG,
            Order::Posg => Indexes::POSG,
            Order::Ospg => Indexes::OSPG,
            Order::Gspo => Indexes::GSPO,
            Order::Gpos => Indexes::GPOS,
            Order::Gosp => Indexes::GOSP,
        })
    }

    /// The positions, the one that decides first in front.
    pub(crate) const fn positions(self) -> [Position; 4] {
        self.arrange([Subject, Predicate, Object, Graph])
    }

    /// The parts of a quad in this order, given as subject, predicate, object and graph.
    pub(crate) const fn arrange<T: Copy>(self, [subject, predicate, object, graph]: [T; 4]) -> [T; 4] {
        match self {
            Order::Spog => [subject, predicate, object, graph],
            Order::Posg => [predicate, object, subject, graph],
            Order::Ospg => [object, subject, predicate, graph],
            Order::Gspo => [graph, subject, predicate, object],
            Order::Gpos => [graph, predicate, object, subject],
            Order::Gosp => [graph, object, subject, predicate],
        }
    }

    /// The parts of a quad as subject, predicate, object and graph, given in this order.
    pub(crate) const fn restore<T: Copy>(self, [first, second, third, fourth]: [T; 4]) -> [T; 4] {
        match self {
            Order::Spog => [first, second, third, fourth],
            Order::Posg => [third, first, second, fourth],
            Order::Ospg => [second, third, first, fourth],
            Order::Gspo => [second, third, fourth, first],
            Order::Gpos => [fourth, second, third, first],
            Order::Gosp => [third, fourth, second, first],
        }
    }
}

#[cfg(test)]
mod tests;
