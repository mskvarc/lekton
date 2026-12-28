//! The decision between nodes that the algorithm finds equal.

use crate::{
    HashAlgorithm,
    budget::{Budget, Unfinished},
    canonicalization::{identifier::Identifier, issuer::Identifiers, mentions::Mentions, neighbours::Neighbours, sort_lines},
    digest::{Digest, Hasher},
};
use alloc::{format, string::String};
use core::fmt::Write;
use lekton_rdf::{Dictionary, TermId};

/// The steps for a statement beside those for hashing it.
const STEPS_PER_LINE: usize = 8;

/// Decides between results with equal hashes and between orders with equal paths.
///
/// RDFC-1.0 leaves both open (section 4.4.3, step 5.3, and section 4.8.3, step 5.4), because equal ones are meant to be the
/// same up to the names of the nodes. That holds without named graphs. The Hash Related Blank Node algorithm (section
/// 4.7.3) however hashes neither the name of the graph in which two nodes share a statement nor how they stand to each other
/// in a statement with three blank nodes. Results can then be equal although the nodes are not interchangeable, and
/// a decision by the order of the input would give isomorphic datasets different canonical forms.
///
/// The statements of the nodes that got an identifier decide instead, written with the identifiers. A run gives an identifier
/// to every neighbour of its node, so these statements hold no node without one. If they are equal as well, the renaming that
/// turns one result into the other keeps every statement of the dataset, and either choice leads to the same text.
pub(super) struct Ties<'a> {
    /// The terms of the dataset.
    dictionary: &'a Dictionary,
    /// The hash function.
    algorithm: HashAlgorithm,
    /// The statements of each node, or `None` for a dataset in which equal results are always the same.
    mentions: Option<&'a Mentions>,
}

impl<'a> Ties<'a> {
    /// The decision for a dataset.
    pub(super) fn new(dictionary: &'a Dictionary, algorithm: HashAlgorithm, mentions: &'a Mentions, neighbours: &Neighbours) -> Ties<'a> {
        Ties {
            dictionary,
            algorithm,
            mentions: neighbours.has_named_graphs().then_some(mentions),
        }
    }

    /// Whether results with equal hashes can differ in this dataset.
    pub(super) const fn matter(&self) -> bool {
        self.mentions.is_some()
    }

    /// Hashes the statements of the nodes that have a temporary identifier from `base` on, written with the present
    /// identifiers. Of results that are equal otherwise, the one with the least hash is taken.
    pub(super) fn hash_statements(&self, base: usize, identifiers: &Identifiers, budget: &mut Budget) -> Result<Digest, Unfinished> {
        let mentions = self.mentions.ok_or(Unfinished)?;
        // No label begins like those that the writer gives by itself, so it writes each one as it is.
        let label = |blank: TermId| {
            let identifier = identifiers.of(mentions.node(blank)?)?;
            Some(match identifier {
                Identifier::Temporary(number) => format!("t{number}"),
                Identifier::Canonical(number) => format!("c{number}"),
            })
        };
        let mut lines = String::new();
        for node in identifiers.temporary.issued().get(base..).ok_or(Unfinished)? {
            for quad in mentions.of(*node)? {
                let before = lines.len();
                writeln!(lines, "{}", quad.display_with(self.dictionary, label))?;
                // Writing and sorting a line takes longer than hashing it.
                budget.spend(STEPS_PER_LINE)?;
                budget.spend_on_hash(lines.len() - before)?;
            }
        }
        let mut hasher = Hasher::new(self.algorithm);
        for line in sort_lines(&lines) {
            hasher.update(line);
        }
        Ok(hasher.finish())
    }
}
