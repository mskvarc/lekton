//! Canonicalizes RDF datasets with the W3C Recommendation RDF Dataset Canonicalization (RDFC-1.0).
//!
//! Two datasets that say the same can differ in the labels of their blank nodes and in the order of their lines.
//! Canonicalization gives every blank node a label that depends on the dataset alone and sorts the lines. The text can then
//! be compared, hashed or signed.
//!
//! ```
//! let document = lekton_nquads::parse("_:someone <http://xmlns.com/foaf/0.1/name> \"Alice\" .")?;
//! let canonical = lekton_canon::canonicalize(&document)?;
//! assert_eq!(
//!     canonical.as_str(),
//!     "_:c14n0 <http://xmlns.com/foaf/0.1/name> \"Alice\" .\n"
//! );
//! println!("{}", canonical.hash());
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! The examples name the crates. A program that depends on `lekton` writes `lekton::canon` for `lekton_canon` and
//! `lekton::nquads` for `lekton_nquads`, so `lekton_canon::canonicalize` reads `lekton::canon::canonicalize` there.
//!
//! - [`canonicalize`]: the canonical form with SHA-256 and the default budget.
//! - [`Options`]: the same with another [`HashAlgorithm`] or another budget.
//! - [`Canonical`]: the canonical text, its [`DatasetHash`] and the label of each blank node.
//! - [`CanonError`]: why there is no canonical form.
//!
//! # Equal datasets
//!
//! Two datasets with the same canonical text are isomorphic. The other way round, this crate gives isomorphic datasets the
//! same text, if the [`HashAlgorithm`] is the same and the budget suffices for both.
//!
//! The text of another implementation can differ in rare cases. RDFC-1.0 leaves open which of two equal hashes comes first
//! (section 4.4.3, step 5.3) and in which order permutations are tried (section 4.8.3, step 5.4), so it allows more than one
//! text for a few datasets with named graphs. This crate always takes the same of them, if the budget suffices. If a text or
//! a hash comes from somewhere else and differs, [`isomorphic`](lekton_rdf::iso::isomorphic) tells whether the datasets do.
//!
//! # Untrusted input
//!
//! A small dataset can be constructed so that canonicalizing it takes longer than anyone can wait, and RDFC-1.0 sections
//! 4.4.3 and 7.1 ask implementations to defend against that. All work that can grow this way, recursion as well as trying
//! out the orders of nodes that look alike, is therefore counted against a budget, which [`Options::budget`] changes. A
//! dataset that needs more gets an error of the kind [`BudgetExceeded`](CanonErrorKind::BudgetExceeded), and
//! [`CanonError::budget`] tells how many steps it had. Keep the default for data that comes from someone else.
//!
//! # Honest data that needs many steps
//!
//! Three shapes of data that nobody made to take long can end with this error too. The numbers below are those of the default
//! budget today, and they are no promise.
//!
//! - A long list whose cells look alike, because its items are blank nodes or equal values. JSON-LD makes one from the
//!   coordinates of a line or an outline, with a list for each point. RDFC-1.0 walks through the whole list from each of its
//!   cells, so the steps grow with the square of the length. With SHA-256 the default is enough for a line with about
//!   1,200 points, for a list of about 1,400 equal values or for a list of about 900 equal objects. SHA-384 and SHA-512
//!   allow about 1,000, 1,200 and 800, because their hashes are longer. A list that is ten times as long needs a
//!   hundred times as many steps.
//! - Two or more nodes that look alike, each with ten or more blank nodes that look alike as well and differ only in what
//!   hangs from them, such as rows of places whose names are in a nested object. Every order of the ten is tried, so the steps
//!   grow with the factorial of their number, and a larger budget hardly helps. A value of its own in each node, such as a
//!   number or a name, avoids it. Nodes that are equal together with all that hangs from them need only one order, so rows with
//!   hundreds of equal places are no problem.
//! - Nine or more blank nodes that look alike and each have a statement about every other one, such as people without names who
//!   all know each other. Every order of them is tried too, so a larger budget hardly helps here either, and a value of its
//!   own in each node avoids it.
//!
//! If you trust the source of a long list, raise the budget with [`Options::budget`]. [`CanonError::budget`] has an example
//! that tries again with more steps.
//!
//! # Stored hashes
//!
//! The canonical text and the hash of a dataset do not change between releases, unless one of them corrects a departure from
//! RDFC-1.0 or follows a corrected RDFC-1.0, which the changelog then names. The W3C may change the specification for the few
//! datasets with named graphs for which it allows more than one text today. The default budget and the number of steps that a
//! dataset needs can change in any release, so a budget that suffices for a dataset today is no promise for a later release.
//!
//! # Language tags
//!
//! RDFC-1.0 leaves open whether the case of a language tag is kept, and advises lowercase. A
//! [`Dictionary`](lekton_rdf::Dictionary) holds tags in lowercase, so `"colour"@en-GB` is canonicalized as
//! `"colour"@en-gb`. Software that keeps the case computes another hash for such a dataset.
#![cfg_attr(doctest, doc = include_str!("../README.md"))]
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod budget;
mod canonical;
mod canonicalization;
mod dataset_hash;
mod digest;
mod ends;
mod error;
mod hash_algorithm;
mod labels;
mod options;

pub use crate::{
    canonical::Canonical,
    dataset_hash::DatasetHash,
    error::{CanonError, CanonErrorKind},
    hash_algorithm::HashAlgorithm,
    labels::Labels,
    options::Options,
};
use lekton_rdf::DatasetView;

/// The canonical form of a dataset, computed with SHA-256 and the default budget.
///
/// The argument is `&document`, or a view from [`Dataset::view`](lekton_rdf::Dataset::view) for a dataset that shares its
/// dictionary. A `&mut Document` or an `Arc<Document>` is passed as [`document.view()`](lekton_rdf::Document::view).
///
/// ```
/// use lekton_canon::canonicalize;
///
/// let first = lekton_nquads::parse("_:a <http://xmlns.com/foaf/0.1/knows> _:b .")?;
/// let second = lekton_nquads::parse("_:x <http://xmlns.com/foaf/0.1/knows> _:y .")?;
/// assert_eq!(
///     canonicalize(&first)?.as_str(),
///     canonicalize(&second)?.as_str()
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// - [`BudgetExceeded`](CanonErrorKind::BudgetExceeded): the dataset needs more work than the budget allows.
/// - [`Internal`](CanonErrorKind::Internal): this crate has a defect.
/// - [`UnknownTerm`](CanonErrorKind::UnknownTerm): the dataset holds an id that is not in its dictionary.
pub fn canonicalize<'a>(dataset: impl Into<DatasetView<'a>>) -> Result<Canonical, CanonError> {
    Options::new().canonicalize(dataset)
}
