//! How a query reads the rows.

use crate::{
    Indexes,
    Pattern,
    Position,
    dataset::{order::Order, row::Row, stretch::Stretch},
};

/// The rows that a query reads, and what has to be checked on each of them.
///
/// The orders that start with the graph and those that end with it are two families. Within a family, the stretch of the
/// order with the most fixed positions in front lies inside that of every other one. Between the two, the pattern alone
/// often cannot say which stretch is shorter. The quads of one graph with one predicate, for example, are among those of
/// the graph and among those of the predicate, and either can be the larger set. The plan then has both, and
/// [`Scan`](crate::iter::Scan) finds out while it reads.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Plan {
    /// The rows that are read first.
    pub(crate) first: Stretch,
    /// Rows of another order that hold every match too, if they can be fewer.
    pub(crate) other: Option<Stretch>,
    /// The pattern, if a row of the first stretch can fail to match it.
    pub(crate) filter: Option<Pattern>,
}

impl Plan {
    /// The plan for a pattern. If the terms at `wanted` are asked for, an order that keeps equal ones side by side is read
    /// first where it can be the better one.
    pub(crate) fn new(indexes: Indexes, pattern: Pattern, wanted: Option<Position>) -> Plan {
        let best = |family: [Order; 3]| {
            let kept = family.into_iter().filter(|order| order.is_in(indexes));
            let starts = kept.map(|order| Start::new(order, pattern, wanted));
            starts.reduce(|best, start| if start.merit() > best.merit() { start } else { best })
        };
        let by_term = best(Order::GRAPH_LAST);
        // An order that starts with the graph is no better for a pattern that takes every graph.
        let is_enough = by_term.is_some() && pattern.takes_every_graph();
        let by_graph = if is_enough { None } else { best(Order::GRAPH_FIRST) };
        let (first, other) = match (by_term, by_graph) {
            (Some(by_term), Some(by_graph)) => by_term.combine(by_graph),
            (only, None) | (None, only) => (only.unwrap_or_else(|| Start::new(Order::Spog, pattern, wanted)), None),
        };
        Plan {
            first: first.stretch(pattern),
            other: other.map(|start| start.stretch(pattern)),
            filter: (!first.decides(pattern)).then_some(pattern),
        }
    }

    /// Whether every quad of the dataset is read and given.
    pub(crate) fn reads_everything(&self) -> bool {
        self.filter.is_none() && self.first.is_everything()
    }
}

/// What a pattern says about the first positions of the rows in one order.
#[derive(Clone, Copy)]
struct Start {
    /// The order.
    order: Order,
    /// The number of first positions that the pattern fixes.
    fixed: usize,
    /// The number of first positions that the pattern narrows, which is one more than the fixed ones if the graph comes
    /// next and can be any but the default graph.
    narrowed: usize,
    /// Whether the wanted terms come right after the fixed positions, so that equal ones are side by side.
    groups: bool,
}

impl Start {
    /// What the pattern says about this order.
    fn new(order: Order, pattern: Pattern, wanted: Option<Position>) -> Start {
        let positions = order.positions();
        let fixed = positions.into_iter().take_while(|position| pattern.fixed_bits(*position).is_some()).count();
        let next = positions.get(fixed).copied();
        let skips_default_graph = next == Some(Position::Graph) && pattern.excludes_default_graph();
        Start {
            order,
            fixed,
            narrowed: fixed + usize::from(skips_default_graph),
            groups: wanted.is_some() && next == wanted,
        }
    }

    /// What makes one order of a family better than another. The more positions are fixed, the fewer rows are read.
    const fn merit(self) -> (usize, bool) {
        (self.fixed, self.groups)
    }

    /// Whether every row that this start leaves is also one that `other` leaves.
    fn is_within(self, other: Start) -> bool {
        let narrowed = self.order.positions();
        let mut asked = other.order.positions().into_iter().take(other.narrowed);
        asked.all(|position| narrowed.iter().take(self.narrowed).any(|own| *own == position))
    }

    /// Which of two orders to read first, and the other one if it can turn out to be better. The graph comes last in `self`
    /// and first in `by_graph`, and the pattern narrows the graph.
    fn combine(self, by_graph: Start) -> (Start, Option<Start>) {
        // An order that groups the wanted terms can jump from one to the next, so it may be better in spite of more rows.
        let (only_self_groups, only_other_groups) = (self.groups && !by_graph.groups, by_graph.groups && !self.groups);
        match (self.is_within(by_graph), by_graph.is_within(self)) {
            (true, true | false) => (self, None),
            (false, true) if only_self_groups => (self, Some(by_graph)),
            (false, true) => (by_graph, None),
            (false, false) if only_other_groups => (by_graph, Some(self)),
            (false, false) => (self, Some(by_graph)),
        }
    }

    /// Whether every row that this start leaves matches the pattern.
    fn decides(self, pattern: Pattern) -> bool {
        let asked = Order::Spog
            .positions()
            .into_iter()
            .filter(|position| pattern.fixed_bits(*position).is_some())
            .count();
        asked + usize::from(pattern.excludes_default_graph()) == self.narrowed && !pattern.repeats_a_variable()
    }

    /// The rows that this start leaves.
    fn stretch(self, pattern: Pattern) -> Stretch {
        let mut parts = [0; 4];
        let bits = self.order.positions().into_iter().map_while(|position| pattern.fixed_bits(position));
        for (part, bits) in parts.iter_mut().zip(bits) {
            *part = bits;
        }
        let high = Row::from_parts(parts).last_with_same(self.fixed);
        // The rows of the default graph have the graph 0, so the named graphs start at 1.
        for part in parts.iter_mut().take(self.narrowed).skip(self.fixed) {
            *part = 1;
        }
        Stretch {
            order: self.order,
            low: Row::from_parts(parts),
            high,
            group_depth: self.groups.then_some(self.fixed + 1),
        }
    }
}

#[cfg(test)]
mod tests;
