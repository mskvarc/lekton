//! One run of the Hash N-Degree Quads algorithm.

use crate::{
    HashAlgorithm,
    budget::{Budget, Unfinished},
    canonicalization::{
        identifier::Identifier,
        issuer::Identifiers,
        mentions::Node,
        n_degree::choice::{Choice, Outcome},
        ties::Ties,
    },
    digest::{Digest, Hasher},
};
use alloc::{boxed::Box, vec::Vec};

/// The room in the data to hash for a list with one node, which gives two identifiers and two hashes of 64 bytes. It keeps the
/// buffer from growing in most runs.
const BYTES_PER_LIST: usize = 160;

/// An entry of the hash to related blank nodes map. A node has one for each position in a statement.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) struct Related {
    /// The hash of the relation.
    pub(super) digest: Digest,
    /// The first of the twins of the node.
    pub(super) twin: Node,
    /// The node.
    pub(super) node: Node,
}

/// A run that is under way.
///
/// The specification describes the algorithm as a recursion. A run here stops where it needs the hash of another node and goes on
/// when it gets it, so its caller can keep the runs that wait in a list.
pub(super) struct Run {
    /// The data to hash, as far as it is known.
    data: Vec<u8>,
    /// The hash to related blank nodes map, ordered by hash.
    related: Vec<Related>,
    /// The number of its entries that were taken already.
    taken: usize,
    /// The list that is being ordered.
    pending: Option<Pending>,
}

/// A list of nodes whose path is not known yet.
enum Pending {
    /// The only node of a list, with the identifier that it got. It has one order and nothing to compare.
    Only(Identifier),
    /// A longer list.
    Choice(Box<Choice>),
}

/// Why a run does not go on by itself.
pub(super) enum Pause {
    /// The hash of this node is needed first.
    Reached(Node),
    /// All data to hash is known.
    Finished,
}

impl Run {
    /// A run for a node with these related nodes.
    pub(super) fn new(mut related: Vec<Related>) -> Run {
        related.sort_unstable();
        Run {
            data: Vec::with_capacity(related.len() * BYTES_PER_LIST),
            related,
            taken: 0,
            pending: None,
        }
    }

    /// Goes on until the hash of another node is needed or the run is finished (section 4.8.3, step 5).
    pub(super) fn advance(&mut self, identifiers: &mut Identifiers, ties: &Ties<'_>, budget: &mut Budget) -> Result<Pause, Unfinished> {
        loop {
            if let Some(Pending::Choice(choice)) = &mut self.pending {
                match choice.advance(identifiers, ties, budget)? {
                    Outcome::Reached(node) => return Ok(Pause::Reached(node)),
                    Outcome::Chosen(path) => self.data.extend_from_slice(&path),
                }
                self.pending = None;
            }
            let rest = self.related.get(self.taken..).ok_or(Unfinished)?;
            let Some(list) = rest.chunk_by(|one, next| one.digest == next.digest).next() else {
                return Ok(Pause::Finished);
            };
            self.taken += list.len();
            if let Some(first) = list.first() {
                first.digest.write_digits(&mut self.data);
            }
            if let [only] = list {
                budget.spend(1)?;
                if let Some(identifier) = identifiers.of(only.node) {
                    identifier.write(&mut self.data);
                } else {
                    let identifier = Identifier::Temporary(identifiers.temporary.next());
                    identifiers.temporary.issue(only.node)?;
                    identifier.write(&mut self.data);
                    self.pending = Some(Pending::Only(identifier));
                    return Ok(Pause::Reached(only.node));
                }
            } else {
                let nodes = list.iter().map(|related| (related.twin, related.node));
                self.pending = Some(Pending::Choice(Box::new(Choice::new(nodes, identifiers, budget)?)));
            }
        }
    }

    /// Takes in the hash of the node that was needed.
    pub(super) fn resume(&mut self, digest: Digest) -> Result<(), Unfinished> {
        match &mut self.pending {
            Some(Pending::Only(identifier)) => {
                identifier.write_with_hash(digest, &mut self.data);
                self.pending = None;
                Ok(())
            }
            Some(Pending::Choice(choice)) => {
                choice.append(digest);
                Ok(())
            }
            None => Err(Unfinished),
        }
    }

    /// The hash of the node (section 4.8.3, step 6).
    pub(super) fn finish(self, algorithm: HashAlgorithm, budget: &mut Budget) -> Result<Digest, Unfinished> {
        budget.spend_on_hash(self.data.len())?;
        let mut hasher = Hasher::new(algorithm);
        hasher.update(&self.data);
        Ok(hasher.finish())
    }
}
