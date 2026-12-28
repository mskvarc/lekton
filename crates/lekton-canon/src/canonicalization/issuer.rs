//! Identifier issuers (RDFC-1.0 section 4.5).

use crate::{
    budget::Unfinished,
    canonicalization::{identifier::Identifier, mentions::Node},
};
use alloc::{vec, vec::Vec};

/// Numbers blank nodes from 0 on in the order in which they are given to it.
///
/// The numbers that were issued last can be taken back. The specification copies an issuer before each attempt instead.
#[derive(Debug)]
pub(super) struct Issuer {
    /// The number of each node that has one.
    numbers: Vec<Option<usize>>,
    /// The nodes that have a number, in the order of the numbers.
    issued: Vec<Node>,
}

impl Issuer {
    /// An issuer for so many nodes, none of which has a number.
    pub(super) fn new(node_count: usize) -> Issuer {
        Issuer {
            numbers: vec![None; node_count],
            issued: Vec::new(),
        }
    }

    /// The number of a node.
    pub(super) fn number(&self, node: Node) -> Option<usize> {
        self.numbers.get(node.index()).copied().flatten()
    }

    /// The next number.
    pub(super) const fn next(&self) -> usize {
        self.issued.len()
    }

    /// Gives a node the next number, unless it has one.
    pub(super) fn issue(&mut self, node: Node) -> Result<(), Unfinished> {
        let number = self.numbers.get_mut(node.index()).ok_or(Unfinished)?;
        if number.is_none() {
            *number = Some(self.issued.len());
            self.issued.push(node);
        }
        Ok(())
    }

    /// The nodes that have a number, in the order of the numbers.
    pub(super) fn issued(&self) -> &[Node] {
        &self.issued
    }

    /// Takes back every number from `count` on.
    pub(super) fn take_back(&mut self, count: usize) -> Result<(), Unfinished> {
        for node in self.issued.drain(count.min(self.issued.len())..) {
            *self.numbers.get_mut(node.index()).ok_or(Unfinished)? = None;
        }
        Ok(())
    }

    /// Takes back every number from `count` on and gives them to the nodes that `issued` returned for them once.
    pub(super) fn restore(&mut self, count: usize, issued: &[Node]) -> Result<(), Unfinished> {
        self.take_back(count)?;
        issued.iter().try_for_each(|node| self.issue(*node))
    }
}

/// The identifiers of the blank nodes at one point of the algorithm.
#[derive(Debug)]
pub(super) struct Identifiers {
    /// The canonical issuer.
    pub(super) canonical: Issuer,
    /// The temporary issuer of the attempt that is under way.
    pub(super) temporary: Issuer,
}

impl Identifiers {
    /// The identifier of a node, which is the canonical one if it has both.
    pub(super) fn of(&self, node: Node) -> Option<Identifier> {
        let canonical = self.canonical.number(node).map(Identifier::Canonical);
        canonical.or_else(|| self.temporary.number(node).map(Identifier::Temporary))
    }
}
