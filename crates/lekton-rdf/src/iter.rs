//! The iterators that methods return.
//!
//! A caller seldom names one of these. They are public so that a struct can hold one and a function can return one.
//!
//! Statements:
//!
//! - [`Scan`]: the quads of a dataset, of a graph or of a query.
//! - [`Graphs`]: the graphs of a dataset.
//!
//! Terms:
//!
//! - [`Terms`]: the terms that stand in one position.
//! - [`QuadTerms`]: the terms of one quad.
//!
//! Blank nodes:
//!
//! - [`BlankLabels`]: the blank nodes and labels of a scope.
//! - [`BijectionPairs`]: the pairs of blank nodes that isomorphism found.
//!
//! ```
//! use lekton_rdf::{Dataset, Pattern, iter::Scan, vocab};
//!
//! fn typed(dataset: &Dataset) -> Scan<'_> {
//!     dataset.scan(Pattern::ANY.predicate(vocab::rdf::TYPE))
//! }
//! assert_eq!(typed(&Dataset::new()).count(), 0);
//! ```

mod graphs;
mod labels;
mod pairs;
mod quad_terms;
mod scan;
mod terms;

pub use crate::iter::{graphs::Graphs, labels::BlankLabels, pairs::BijectionPairs, quad_terms::QuadTerms, scan::Scan, terms::Terms};
