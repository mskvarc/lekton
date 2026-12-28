//! The mapping while it is put together from those of the components.

use crate::iso::{
    Bijection,
    budget::{Budget, Unfinished},
    components::{Components, Span},
    incidence::Incidence,
    partition::Partition,
    sides::{Side, Sides},
    table::Table,
};
use alloc::vec::Vec;

/// Which blank node of the second graph each of the first one is mapped to, as far as it is known.
///
/// Comparing two components changes nothing but the entries of their own nodes.
#[derive(Debug)]
pub(super) struct Partners(Table<u32>);

impl Partners {
    /// No node of graphs with so many blank nodes each has a partner yet.
    pub(super) fn new(blank_count: u32) -> Partners {
        Partners(Table::filled(0, blank_count))
    }

    /// Maps the nodes of the first graph in a span whose class has one node of each graph.
    pub(super) fn set_by_class(&mut self, span: Span, components: &Components, partition: &Partition, budget: &mut Budget) -> Result<(), Unfinished> {
        budget.spend(span.length as usize)?;
        for node in components.nodes(Side::First, span)? {
            if let Some(partner) = partition.only_partner(*node)? {
                *self.0.get_mut(*node)? = partner;
            }
        }
        Ok(())
    }

    /// Maps each node of the first graph in a span to the one that has its place in the second graph.
    pub(super) fn set_by_place(&mut self, span: Span, components: &Components, budget: &mut Budget) -> Result<(), Unfinished> {
        budget.spend(span.length as usize)?;
        for (node, partner) in components.nodes(Side::First, span)?.iter().zip(components.nodes(Side::Second, span)?) {
            *self.0.get_mut(*node)? = *partner;
        }
        Ok(())
    }

    /// The mapping of the blank nodes themselves.
    pub(super) fn bijection(&self, graphs: &Sides<Incidence>) -> Result<Bijection, Unfinished> {
        let mut pairs = Vec::with_capacity(graphs.first.blanks().len());
        for (node, blank) in (0..).zip(graphs.first.blanks()) {
            let partner = graphs.second.blanks().get(self.0.get(node)? as usize).ok_or(Unfinished)?;
            pairs.push((*blank, *partner));
        }
        Ok(Bijection::new(pairs))
    }
}
