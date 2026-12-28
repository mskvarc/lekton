//! The Hash N-Degree Quads algorithm (RDFC-1.0 section 4.8) and the step that needs it (section 4.4.3, step 5).

mod choice;
mod path;
mod permutation;
mod run;

use crate::{
    HashAlgorithm,
    budget::{Budget, Unfinished},
    canonicalization::{
        first_degree::FirstDegree,
        identifier::Identifier,
        issuer::{Identifiers, Issuer},
        memo::{Key, Memo},
        mentions::Node,
        n_degree::run::{Pause, Related, Run},
        neighbours::{Neighbour, Neighbours},
        ties::Ties,
        twins::Twins,
    },
    digest::{Digest, Hasher},
};
use alloc::vec::Vec;
use core::{fmt::Write, mem};

/// Tells apart the blank nodes that have the same first degree hash.
pub(super) struct NDegreeHashing<'a> {
    /// The hash function.
    algorithm: HashAlgorithm,
    /// The first degree hash of each node.
    first_degree: &'a FirstDegree,
    /// Which nodes share a statement.
    neighbours: &'a Neighbours,
    /// Which nodes can change places.
    twins: Twins,
    /// What decides between equal hashes.
    ties: Ties<'a>,
    /// The identifiers that were issued so far.
    identifiers: Identifiers,
    /// Hashes of relations.
    relations: Memo,
    /// The steps that are left.
    budget: &'a mut Budget,
}

/// The hash of a node with a temporary issuer of its own, which is a result in the hash path list (section 4.4.3, step 5.1).
/// The fields are in the order in which they decide which result comes first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Attempt {
    /// The hash.
    digest: Digest,
    /// What decides between equal hashes, if they matter.
    tie: Option<Digest>,
    /// The node.
    node: Node,
}

impl<'a> NDegreeHashing<'a> {
    /// Starts with the canonical identifiers of the nodes whose first degree hash no other node has.
    pub(super) fn new(
        algorithm: HashAlgorithm,
        first_degree: &'a FirstDegree,
        neighbours: &'a Neighbours,
        twins: Twins,
        ties: Ties<'a>,
        canonical: Issuer,
        budget: &'a mut Budget,
    ) -> NDegreeHashing<'a> {
        let node_count = first_degree.len();
        NDegreeHashing {
            algorithm,
            first_degree,
            neighbours,
            twins,
            ties,
            identifiers: Identifiers {
                canonical,
                temporary: Issuer::new(node_count),
            },
            relations: Memo::new(4 * node_count),
            budget,
        }
    }

    /// The canonical identifiers.
    pub(super) fn into_canonical(self) -> Issuer {
        self.identifiers.canonical
    }

    /// Issues canonical identifiers for the nodes of one first degree hash, and for the nodes that are reached from them
    /// (section 4.4.3, steps 5.1 to 5.3).
    ///
    /// The specification keeps the issuer of each attempt. Together they can take memory with the square of the number of nodes,
    /// so the attempts that are needed are made again instead. Most are not. An attempt gives an identifier to every node that can
    /// be reached from its own one, so a node that has a canonical one by the time its turn comes would add nothing. An attempt from
    /// a node whose first twin made one would give the same identifiers, up to a map that keeps every statement.
    pub(super) fn issue_for(&mut self, nodes: &[Node]) -> Result<(), Unfinished> {
        let mut attempts = Vec::new();
        for node in nodes {
            if self.identifiers.canonical.number(*node).is_none() && self.twins.first(*node)? == *node {
                attempts.push(Attempt {
                    digest: self.attempt(*node)?,
                    tie: None,
                    node: *node,
                });
            }
        }
        attempts.sort_unstable();
        if self.ties.matter() {
            for equal in attempts.chunk_by_mut(|one, next| one.digest == next.digest).filter(|equal| equal.len() > 1) {
                for attempt in &mut *equal {
                    self.attempt(attempt.node)?;
                    attempt.tie = Some(self.ties.hash_statements(0, &self.identifiers, self.budget)?);
                }
                equal.sort_unstable();
            }
        }
        for Attempt { node, .. } in attempts {
            if self.identifiers.canonical.number(node).is_none() {
                self.attempt(node)?;
                for node in self.identifiers.temporary.issued() {
                    self.identifiers.canonical.issue(*node)?;
                }
            }
        }
        Ok(())
    }

    /// Hashes a node with a new temporary issuer (section 4.4.3, step 5.2), which is left as the hashing left it.
    fn attempt(&mut self, node: Node) -> Result<Digest, Unfinished> {
        self.identifiers.temporary.take_back(0)?;
        self.identifiers.temporary.issue(node)?;
        self.hash_n_degree_quads(node)
    }

    /// Hashes a node together with everything that its neighbours lead to.
    ///
    /// The temporary issuer is left with the identifiers of the path that was chosen. The specification describes this as a
    /// recursion, which is as deep as the longest path through the blank nodes. The runs that wait for another one are
    /// kept in a list here, so that no dataset can overflow the stack of the program.
    fn hash_n_degree_quads(&mut self, node: Node) -> Result<Digest, Unfinished> {
        let mut waiting = Vec::new();
        let mut run = self.start_run(node)?;
        loop {
            match run.advance(&mut self.identifiers, &self.ties, self.budget)? {
                Pause::Reached(node) => {
                    let next = self.start_run(node)?;
                    waiting.push(mem::replace(&mut run, next));
                }
                Pause::Finished => {
                    let digest = run.finish(self.algorithm, self.budget)?;
                    let Some(caller) = waiting.pop() else {
                        return Ok(digest);
                    };
                    run = caller;
                    run.resume(digest)?;
                }
            }
        }
    }

    /// Hashes the relation of a node to each of its neighbours (section 4.8.3, steps 1 to 3).
    fn start_run(&mut self, node: Node) -> Result<Run, Unfinished> {
        let neighbours = self.neighbours.of(node)?;
        let mut related = Vec::with_capacity(neighbours.len());
        for neighbour in neighbours {
            related.push(Related {
                digest: self.hash_related_blank_node(neighbour)?,
                twin: self.twins.first(neighbour.node)?,
                node: neighbour.node,
            });
        }
        Ok(Run::new(related))
    }

    /// The Hash Related Blank Node algorithm (section 4.7).
    fn hash_related_blank_node(&mut self, neighbour: &Neighbour) -> Result<Digest, Unfinished> {
        let identifier = self.identifiers.of(neighbour.node);
        let key = match identifier {
            Some(identifier) => Key::named(neighbour.relation, identifier),
            None => Key::unnamed(neighbour.relation, self.first_degree.group(neighbour.node)?),
        };
        if let Some(digest) = self.relations.get(key) {
            self.budget.spend(1)?;
            return Ok(digest);
        }
        let start = self.neighbours.input_start(neighbour.relation)?;
        let mut hasher = Hasher::new(self.algorithm);
        hasher.update(start);
        let mut bytes = start.len();
        if let Some(identifier) = identifier {
            write!(hasher, "{identifier}")?;
            bytes += Identifier::MOST_BYTES;
        } else {
            let digest = self.first_degree.digest(neighbour.node)?;
            write!(hasher, "{digest}")?;
            bytes += 2 * digest.as_bytes().len();
        }
        self.budget.spend_on_hash(bytes)?;
        let digest = hasher.finish();
        self.relations.put(key, digest);
        Ok(digest)
    }
}

#[cfg(test)]
pub(super) mod tests;
