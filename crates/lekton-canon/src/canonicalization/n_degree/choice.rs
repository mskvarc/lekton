//! The choice of the least path among the orders of related blank nodes.

use crate::{
    budget::{Budget, Unfinished},
    canonicalization::{
        identifier::Identifier,
        issuer::{Identifiers, Issuer},
        mentions::Node,
        n_degree::{path::Path, permutation::next_permutation},
        ties::Ties,
    },
    digest::Digest,
};
use alloc::{boxed::Box, collections::BinaryHeap, vec::Vec};
use core::{
    cmp::{Ordering, Reverse},
    mem,
};

/// The nodes of one entry of the hash to related blank nodes map, while their orders are tried (section 4.8.3, steps 5.2
/// to 5.6).
///
/// The specification tries every order of the whole list. Here only the nodes without an identifier are put into every
/// order. The path of an order starts with the identifiers of all nodes, where a node without one gets the next temporary
/// identifier, and goes on with the hashes of the nodes that got one, in the order in which they got it. For a given order
/// of the nodes without an identifier the rest of the path is therefore fixed, and the places of the other nodes that give the
/// least path are found by merging.
///
/// Twins can change places, together with everything that hangs from them, and every statement stays. None of them and no node that
/// hangs from them has an identifier yet, because the only way to them is through the node of the run. Two orders that differ in
/// the places of twins alone therefore have the same path and lead to the same canonical form, and one of them is tried.
pub(super) struct Choice {
    /// The number of temporary identifiers before the choice.
    base: usize,
    /// The number of nodes in the list, with repetitions.
    length: usize,
    /// The identifiers of the nodes that had one, once for each time the node is in the list.
    known: Vec<Identifier>,
    /// The nodes without an identifier in the order that is being tried.
    order: Vec<Unnamed>,
    /// The number of them whose hash is in the path.
    hashed: usize,
    /// The path of the order.
    path: Path,
    /// The order with the least path so far.
    best: Option<Box<Tried>>,
}

/// A related node that had no identifier.
#[derive(Clone, Copy, Debug)]
struct Unnamed {
    /// The first of the twins of the node.
    twin: Node,
    /// The node.
    node: Node,
    /// How often it is in the list.
    count: usize,
}

// A derive would tell twins apart, and all of their orders would be tried.
impl PartialEq for Unnamed {
    fn eq(&self, other: &Unnamed) -> bool {
        self.twin == other.twin
    }
}

impl Eq for Unnamed {}

impl Ord for Unnamed {
    fn cmp(&self, other: &Unnamed) -> Ordering {
        self.twin.cmp(&other.twin)
    }
}

impl PartialOrd for Unnamed {
    fn partial_cmp(&self, other: &Unnamed) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// What an order led to.
struct Tried {
    /// The path.
    path: Vec<u8>,
    /// The hash that decides if the path of another order is equal, once it was needed.
    statements: Option<Digest>,
    /// The nodes that got a temporary identifier, in the order in which they got it.
    issued: Vec<Node>,
}

/// How far a choice came.
pub(super) enum Outcome {
    /// The path needs the hash of this node next.
    Reached(Node),
    /// This is the least path, and the temporary issuer is left as its order left it.
    Chosen(Vec<u8>),
}

impl Choice {
    /// Starts with the first order of a list, which has each node behind the first one of its twins. The list is in ascending order.
    pub(super) fn new(list: impl ExactSizeIterator<Item = (Node, Node)>, identifiers: &mut Identifiers, budget: &mut Budget) -> Result<Choice, Unfinished> {
        let mut choice = Choice {
            base: identifiers.temporary.issued().len(),
            length: list.len(),
            known: Vec::new(),
            order: Vec::new(),
            hashed: 0,
            path: Path::new(),
            best: None,
        };
        for (twin, node) in list {
            match (identifiers.of(node), choice.order.last_mut()) {
                (Some(identifier), Some(_) | None) => choice.known.push(identifier),
                (None, Some(before)) if before.node == node => before.count += 1,
                (None, Some(_) | None) => choice.order.push(Unnamed { twin, node, count: 1 }),
            }
        }
        choice.begin_order(&mut identifiers.temporary, budget)?;
        Ok(choice)
    }

    /// Goes on until a hash is needed or the least path is found.
    pub(super) fn advance(&mut self, identifiers: &mut Identifiers, ties: &Ties<'_>, budget: &mut Budget) -> Result<Outcome, Unfinished> {
        loop {
            let is_behind = match &self.best {
                Some(best) => self.path.is_behind(&best.path)?,
                None => false,
            };
            if !is_behind && let Some(unnamed) = self.order.get(self.hashed) {
                return Ok(Outcome::Reached(unnamed.node));
            }
            let path = mem::replace(&mut self.path, Path::new()).into_text();
            let is_last = !next_permutation(&mut self.order);
            if is_last && self.best.is_none() {
                return Ok(Outcome::Chosen(path));
            }
            if !is_behind {
                self.keep_if_better(path, identifiers, ties, budget)?;
            }
            if is_last {
                return self.return_to_best(&mut identifiers.temporary);
            }
            identifiers.temporary.take_back(self.base)?;
            self.begin_order(&mut identifiers.temporary, budget)?;
        }
    }

    /// Keeps the order that has just been tried, unless an earlier one is as good (section 4.8.3, step 5.4.6). The temporary
    /// identifiers behind the first `base` ones are of no use afterwards.
    fn keep_if_better(&mut self, path: Vec<u8>, identifiers: &mut Identifiers, ties: &Ties<'_>, budget: &mut Budget) -> Result<(), Unfinished> {
        let mut statements = None;
        let issued = identifiers.temporary.issued().get(self.base..).ok_or(Unfinished)?.to_vec();
        budget.spend_on_numbers(issued.len())?;
        if let Some(best) = &mut self.best {
            let order = path.cmp(&best.path);
            if order == Ordering::Greater || (order == Ordering::Equal && !ties.matter()) {
                return Ok(());
            }
            if order == Ordering::Equal {
                statements = Some(ties.hash_statements(self.base, identifiers, budget)?);
                if best.statements.is_none() {
                    identifiers.temporary.restore(self.base, &best.issued)?;
                    best.statements = Some(ties.hash_statements(self.base, identifiers, budget)?);
                }
                if best.statements <= statements {
                    return Ok(());
                }
            }
        }
        self.best = Some(Box::new(Tried { path, statements, issued }));
        Ok(())
    }

    /// Adds the hash of the node that was reached to the path (section 4.8.3, steps 5.4.5.2 and 5.4.5.3).
    pub(super) fn append(&mut self, digest: Digest) {
        self.path.push_hash(Identifier::Temporary(self.base + self.hashed), digest);
        self.hashed += 1;
    }

    /// Issues identifiers in the present order and starts its path with them (section 4.8.3, step 5.4.4).
    ///
    /// The least identifier that is at hand comes next each time. A new one is at hand as soon as the new one before it was
    /// used, and stays so for the repetitions of its node.
    fn begin_order(&mut self, issuer: &mut Issuer, budget: &mut Budget) -> Result<(), Unfinished> {
        budget.spend(self.length)?;
        for unnamed in &self.order {
            issuer.issue(unnamed.node)?;
        }
        self.hashed = 0;
        self.path = Path::new();
        let mut new = (self.base..).map(Identifier::Temporary).zip(&self.order).peekable();
        let mut at_hand: BinaryHeap<_> = self.known.iter().map(|identifier| Reverse((*identifier, 1))).collect();
        at_hand.extend(new.peek().map(|(identifier, unnamed)| Reverse((*identifier, unnamed.count))));
        while let Some(Reverse((identifier, count))) = at_hand.pop() {
            self.path.push(identifier);
            if count > 1 {
                at_hand.push(Reverse((identifier, count - 1)));
            }
            if new.next_if(|(next, _)| *next == identifier).is_some() {
                at_hand.extend(new.peek().map(|(identifier, unnamed)| Reverse((*identifier, unnamed.count))));
            }
        }
        Ok(())
    }

    /// Gives the least path, and the identifiers that its order issued to the nodes that it issued them to.
    fn return_to_best(&mut self, issuer: &mut Issuer) -> Result<Outcome, Unfinished> {
        let best = self.best.take().ok_or(Unfinished)?;
        issuer.restore(self.base, &best.issued)?;
        Ok(Outcome::Chosen(best.path))
    }
}

#[cfg(test)]
mod tests;
