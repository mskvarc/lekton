//! Whether two datasets say the same, whatever their blank nodes are called.
//!
//! Two datasets are isomorphic when a one-to-one mapping between their blank nodes turns one into the other (RDF 1.1
//! Concepts sections 3.6 and 4.1). [`isomorphic`] answers yes or no and [`bijection`] gives the mapping. Both take
//! `&document`, or the [view](crate::Dataset::view) of a dataset that shares its dictionary with others.
//!
//! ```
//! use lekton_rdf::{Document, iso, vocab};
//!
//! let mut first = Document::new();
//! let list = first.blank("list")?;
//! first.add(list, vocab::rdf::REST, vocab::rdf::NIL)?;
//!
//! let mut second = Document::new();
//! let other = second.blank("other")?;
//! second.add(other, vocab::rdf::REST, vocab::rdf::NIL)?;
//!
//! assert!(iso::isomorphic(&first, &second)?);
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! - [`isomorphic`] and [`bijection`]: the comparison with the default budget.
//! - [`Options`]: the comparison with a budget of the caller's choice.
//! - [`Bijection`]: which blank node of one dataset is which of the other.
//! - [`IsoError`] and [`IsoErrorKind`]: why there is no answer.
//!
//! # The budget
//!
//! No known algorithm is fast for every pair of datasets, and an attacker can construct a small pair that keeps any of
//! them busy. The comparison therefore stops after a limited amount of work and returns an error of the kind
//! [`BudgetExceeded`](IsoErrorKind::BudgetExceeded). An answer is always exact, and the budget only decides
//! whether there is one. The default budget grows with the number of blank nodes in all statements, where a node counts once
//! for each position. [`Options`] sets another budget or none, and [`IsoError::budget`] says which one ran out.
//!
//! The default is enough for datasets of any size whose blank nodes differ in what surrounds them, also far away, for any
//! number of separate parts that are equal or have different sizes, and for groups of nodes with the same neighbours. These
//! need work in proportion to their size. More is needed in three cases, which can end without an answer.
//!
//! - Many parts of the same size that differ, although each blank node in them has as many neighbours of each sort as the
//!   others. Each such part is compared with others until one is equal to it.
//! - A large part in which all blank nodes look alike in this way, and few can stand for each other. The work for it can
//!   grow with the square of its size.
//! - Graphs that are constructed to defeat such a comparison. The work for them can grow exponentially.

mod budget;
mod comparison;
mod components;
mod error;
mod incidence;
mod mapping;
mod matching;
mod options;
mod partition;
mod partners;
mod refinement;
mod search;
mod sides;
mod statements;
mod table;

use crate::DatasetView;
pub use crate::iso::{
    error::{IsoError, IsoErrorKind},
    mapping::Bijection,
    options::Options,
};

/// Whether two datasets are isomorphic, within the default budget.
///
/// Each argument is `&document`, or a view from [`Dataset::view`](crate::Dataset::view). They can have dictionaries of their
/// own or share one. A `&mut Document` or an `Arc<Document>` is passed as [`document.view()`](crate::Document::view).
///
/// ```
/// use lekton_rdf::{Document, iso};
///
/// assert!(iso::isomorphic(&Document::new(), &Document::new())?);
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// - [`BudgetExceeded`](IsoErrorKind::BudgetExceeded): the budget ran out before the answer was certain.
/// - [`Capacity`](IsoErrorKind::Capacity): a dataset uses blank nodes more often than a comparison can count.
/// - [`Internal`](IsoErrorKind::Internal): this crate has a defect.
/// - [`UnknownTerm`](crate::iso::IsoErrorKind::UnknownTerm): a dataset holds an id that is not in its dictionary.
pub fn isomorphic<'a, 'b>(first: impl Into<DatasetView<'a>>, second: impl Into<DatasetView<'b>>) -> Result<bool, IsoError> {
    Options::new().isomorphic(first, second)
}

/// The mapping of blank nodes that turns `from` into `to`, within the default budget. `None` means that the datasets are not
/// isomorphic.
///
/// The order of the arguments decides which side the mapping starts at. [`Bijection::get`] takes ids of `from` and gives
/// ids of `to`.
///
/// If several mappings do, one of them is returned. With one version of the library it is the same one every time. Datasets
/// without blank nodes that hold the same statements have an empty mapping.
///
/// ```
/// use lekton_rdf::{Document, iso, vocab};
///
/// let mut from = Document::new();
/// let list = from.blank("list")?;
/// from.add(list, vocab::rdf::REST, vocab::rdf::NIL)?;
///
/// let mut to = Document::new();
/// let other = to.blank("other")?;
/// to.add(other, vocab::rdf::REST, vocab::rdf::NIL)?;
///
/// let bijection = iso::bijection(&from, &to)?;
/// assert_eq!(bijection.and_then(|pairs| pairs.get(list)), Some(other));
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Errors
///
/// - [`BudgetExceeded`](IsoErrorKind::BudgetExceeded): the budget ran out before the answer was certain.
/// - [`Capacity`](IsoErrorKind::Capacity): a dataset uses blank nodes more often than a comparison can count.
/// - [`Internal`](IsoErrorKind::Internal): this crate has a defect.
/// - [`UnknownTerm`](crate::iso::IsoErrorKind::UnknownTerm): a dataset holds an id that is not in its dictionary.
pub fn bijection<'a, 'b>(from: impl Into<DatasetView<'a>>, to: impl Into<DatasetView<'b>>) -> Result<Option<Bijection>, IsoError> {
    Options::new().bijection(from, to)
}

#[cfg(test)]
mod tests;
