//! Which statements use which blank node.

use crate::{budget::Unfinished, ends::Ends};
use alloc::vec::Vec;
use lekton_rdf::{Dataset, Quad, TermId};

/// The number of a blank node, counted from 0 in the order of the ids.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) struct Node(usize);

impl Node {
    /// Every number from 0 on.
    pub(super) fn all() -> impl Iterator<Item = Node> {
        (0..).map(Node)
    }

    /// The place of the node in a list with an entry for each node.
    pub(super) const fn index(self) -> usize {
        self.0
    }
}

/// The blank node to quads map of the canonicalization state (section 4.2).
#[derive(Debug)]
pub(super) struct Mentions {
    /// The nodes in the order of their ids, which is that of their numbers.
    blanks: Vec<TermId>,
    /// The statements that use each node, those of one node side by side.
    quads: Vec<Quad>,
    /// Where the statements of each node end, which is where those of the next one start.
    ends: Ends,
}

impl Mentions {
    /// Collects the statements with blank nodes. A node has a set of statements, so one that holds the node twice counts
    /// once (section 4.4.3, step 2.1).
    pub(super) fn new(dataset: &Dataset) -> Mentions {
        let blanks_of = |quad: Quad| quad.terms().filter(|term| term.is_blank());
        let mut uses: Vec<(TermId, Quad)> = dataset.iter().flat_map(|quad| blanks_of(quad).map(move |blank| (blank, quad))).collect();
        uses.sort_unstable();
        uses.dedup();
        let mut mentions = Mentions {
            blanks: Vec::new(),
            quads: Vec::with_capacity(uses.len()),
            ends: Ends::with_capacity(0),
        };
        for uses in uses.chunk_by(|(one, _), (next, _)| one == next) {
            mentions.blanks.extend(uses.first().map(|(blank, _)| *blank));
            mentions.quads.extend(uses.iter().map(|(_, quad)| *quad));
            mentions.ends.push(mentions.quads.len());
        }
        mentions
    }

    /// The number of statements of all nodes together.
    pub(super) const fn len(&self) -> usize {
        self.quads.len()
    }

    /// The blank nodes in the order of their numbers.
    pub(super) fn blanks(&self) -> &[TermId] {
        &self.blanks
    }

    /// The blank node with a number.
    pub(super) fn blank(&self, node: Node) -> Result<TermId, Unfinished> {
        self.blanks.get(node.index()).copied().ok_or(Unfinished)
    }

    /// The number of a blank node.
    pub(super) fn node(&self, blank: TermId) -> Option<Node> {
        self.blanks.binary_search(&blank).ok().map(Node)
    }

    /// The statements that use a node, which is its mention set.
    pub(super) fn of(&self, node: Node) -> Result<&[Quad], Unfinished> {
        self.ends.range(node.index()).and_then(|range| self.quads.get(range)).ok_or(Unfinished)
    }
}

#[cfg(test)]
mod tests;
