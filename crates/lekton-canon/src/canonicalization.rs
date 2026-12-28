//! The canonicalization algorithm (RDFC-1.0 section 4.4).

mod first_degree;
mod identifier;
mod issuer;
mod memo;
mod mentions;
mod n_degree;
mod neighbours;
mod ties;
mod twins;

use crate::{
    CanonError,
    Canonical,
    HashAlgorithm,
    budget::{Budget, Limit, Unfinished},
    canonicalization::{
        first_degree::FirstDegree,
        issuer::Issuer,
        mentions::Mentions,
        n_degree::NDegreeHashing,
        neighbours::Neighbours,
        ties::Ties,
        twins::Twins,
    },
    labels::LabelTable,
};
use alloc::{string::String, vec::Vec};
use core::fmt::Write;
use lekton_rdf::{DatasetView, TermId};

/// Gives the canonical form of a dataset.
pub(crate) fn canonicalize(view: DatasetView<'_>, algorithm: HashAlgorithm, limit: Limit) -> Result<Canonical, CanonError> {
    if let Some(term) = view.unknown_term() {
        return Err(CanonError::unknown_term(term));
    }
    let mentions = Mentions::new(view.dataset());
    let mut budget = Budget::new(limit.steps(mentions.len()));
    find_canonical_form(view, &mentions, algorithm, &mut budget).map_err(|Unfinished| CanonError::unfinished(&budget))
}

/// Gives the canonical form of a dataset whose dictionary has all of its terms.
fn find_canonical_form(view: DatasetView<'_>, mentions: &Mentions, algorithm: HashAlgorithm, budget: &mut Budget) -> Result<Canonical, Unfinished> {
    let issuer = issue_identifiers(view, mentions, algorithm, budget)?;
    let labels = label_blank_nodes(mentions, &issuer)?;
    let text = write_canonical_form(view, &labels)?;
    Ok(Canonical::new(text, labels, algorithm))
}

/// Issues a canonical identifier for each blank node (section 4.4.3, steps 3 to 5).
fn issue_identifiers(view: DatasetView<'_>, mentions: &Mentions, algorithm: HashAlgorithm, budget: &mut Budget) -> Result<Issuer, Unfinished> {
    let first_degree = FirstDegree::new(mentions, view.dictionary(), algorithm, budget)?;
    let blank_count = mentions.blanks().len();
    let mut canonical = Issuer::new(blank_count);
    for list in first_degree.lists() {
        if let [node] = list.as_slice() {
            canonical.issue(*node)?;
        }
    }
    if canonical.issued().len() == blank_count {
        return Ok(canonical);
    }

    let neighbours = Neighbours::new(mentions, view.dictionary())?;
    let twins = Twins::new(mentions, &neighbours, &canonical)?;
    let ties = Ties::new(view.dictionary(), algorithm, mentions, &neighbours);
    let mut hashing = NDegreeHashing::new(algorithm, &first_degree, &neighbours, twins, ties, canonical, budget);
    for list in first_degree.lists().iter().filter(|list| list.len() > 1) {
        hashing.issue_for(list)?;
    }
    Ok(hashing.into_canonical())
}

/// The labels of all blank nodes. Every node has to have an identifier, because the writer would make up a label for one
/// without.
fn label_blank_nodes(mentions: &Mentions, issuer: &Issuer) -> Result<LabelTable, Unfinished> {
    let blanks: Vec<TermId> = issuer.issued().iter().map(|node| mentions.blank(*node)).collect::<Result<_, _>>()?;
    if blanks.len() == mentions.blanks().len() {
        Ok(LabelTable::new(blanks)?)
    } else {
        Err(Unfinished)
    }
}

/// Writes the dataset as canonical N-Quads with its canonical identifiers (section 5).
fn write_canonical_form(view: DatasetView<'_>, labels: &LabelTable) -> Result<String, Unfinished> {
    let mut text = String::new();
    for quad in view.dataset() {
        writeln!(text, "{}", quad.display_with(view.dictionary(), |blank| labels.get(blank)))?;
    }
    Ok(sort_lines(&text).concat())
}

/// The lines of canonical N-Quads by code point, each with its line feed. A line feed inside a literal is escaped, so each
/// one ends a statement.
fn sort_lines(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = text.split_inclusive('\n').collect();
    lines.sort_unstable();
    lines
}

#[cfg(test)]
mod tests;
