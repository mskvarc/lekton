//! The Hash First Degree Quads algorithm (RDFC-1.0 section 4.6).

use crate::{
    HashAlgorithm,
    budget::{Budget, Unfinished},
    canonicalization::{
        mentions::{Mentions, Node},
        sort_lines,
    },
    digest::{Digest, Hasher},
};
use alloc::{string::String, vec, vec::Vec};
use core::fmt::Write;
use lekton_rdf::{Dictionary, Quad, TermId};

/// The first degree hash of every blank node, and the hash to blank nodes map (section 4.2).
#[derive(Debug)]
pub(super) struct FirstDegree {
    /// The hash of each node.
    digests: Vec<Digest>,
    /// The number of the list that each node is in.
    groups: Vec<usize>,
    /// The nodes that share a hash, in the order of the hashes. Those of one hash are in the order of their numbers.
    lists: Vec<Vec<Node>>,
}

impl FirstDegree {
    /// Hashes every blank node (section 4.4.3, step 3).
    pub(super) fn new(mentions: &Mentions, dictionary: &Dictionary, algorithm: HashAlgorithm, budget: &mut Budget) -> Result<FirstDegree, Unfinished> {
        let mut lines = String::new();
        let mut digests = Vec::with_capacity(mentions.blanks().len());
        for (node, blank) in Node::all().zip(mentions.blanks()) {
            let quads = mentions.of(node)?;
            budget.spend(quads.len())?;
            digests.push(hash_first_degree_quads(*blank, quads, dictionary, algorithm, &mut lines)?);
        }
        let mut nodes: Vec<(Digest, Node)> = digests.iter().copied().zip(Node::all()).collect();
        nodes.sort_unstable();
        let lists: Vec<Vec<Node>> = nodes
            .chunk_by(|(one, _), (next, _)| one == next)
            .map(|list| list.iter().map(|(_, node)| *node).collect())
            .collect();
        let mut groups = vec![0; digests.len()];
        for (number, list) in lists.iter().enumerate() {
            for node in list {
                *groups.get_mut(node.index()).ok_or(Unfinished)? = number;
            }
        }
        Ok(FirstDegree { digests, groups, lists })
    }

    /// The number of nodes.
    pub(super) const fn len(&self) -> usize {
        self.digests.len()
    }

    /// The hash of a node.
    pub(super) fn digest(&self, node: Node) -> Result<Digest, Unfinished> {
        self.digests.get(node.index()).copied().ok_or(Unfinished)
    }

    /// The number of the list that a node is in, which stands for its hash.
    pub(super) fn group(&self, node: Node) -> Result<usize, Unfinished> {
        self.groups.get(node.index()).copied().ok_or(Unfinished)
    }

    /// The nodes of each hash, in the order of the hashes.
    pub(super) fn lists(&self) -> &[Vec<Node>] {
        &self.lists
    }
}

/// Hashes the statements that use a blank node, with `_:a` for the node and `_:z` for every other one.
///
/// `quads` are the statements that use the node. `lines` is room for the statements, and what it holds is replaced.
fn hash_first_degree_quads(blank: TermId, quads: &[Quad], dictionary: &Dictionary, algorithm: HashAlgorithm, lines: &mut String) -> Result<Digest, Unfinished> {
    lines.clear();
    for quad in quads {
        let written = quad.display_with(dictionary, |term| Some(if term == blank { "a" } else { "z" }));
        writeln!(lines, "{written}")?;
    }
    let mut hasher = Hasher::new(algorithm);
    for line in sort_lines(lines) {
        hasher.update(line);
    }
    Ok(hasher.finish())
}

#[cfg(test)]
mod tests;
