//! The types that write terms, statements and graphs with `Display`.
//!
//! Each spells what it writes as canonical N-Quads prescribes, and borrows the document or the dictionary that the ids belong
//! to. A caller seldom names one of these. They are public so that a struct can hold one and a function can return one.
//!
//! - [`DisplayTerm`]: one term.
//! - [`DisplayTermWith`]: one term, with labels of the caller for blank nodes.
//! - [`DisplayQuad`]: one statement.
//! - [`DisplayQuadWith`]: one statement, with labels of the caller for blank nodes.
//! - [`DisplayGraph`]: one graph, a line for each triple.
//! - [`Names`]: where the terms and the labels come from, such as a document or a dictionary.
//!
//! A whole dataset is written by the `Display` of [`Document`](crate::Document) and of
//! [`DatasetView`](crate::DatasetView).
//!
//! ```
//! use lekton_rdf::{Document, Quad, display::DisplayTerm};
//!
//! fn graph_name(quad: Quad, document: &Document) -> Option<DisplayTerm<'_>> {
//!     quad.graph().term().map(|name| name.display(document))
//! }
//! ```

mod escape;
mod names;
mod spelling;

use crate::{GraphView, Quad, TermId};
use core::fmt;
pub use names::Names;

/// Writes one term. [`TermId::display`] returns it.
///
/// ```
/// use lekton_rdf::{Dictionary, vocab};
///
/// let dictionary = Dictionary::new();
/// assert_eq!(
///     vocab::rdf::NIL.display(&dictionary).to_string(),
///     "<http://www.w3.org/1999/02/22-rdf-syntax-ns#nil>"
/// );
/// ```
#[derive(Clone, Copy)]
pub struct DisplayTerm<'a> {
    /// The term to write.
    term: TermId,
    /// What the ids stand for.
    names: Names<'a>,
}

impl<'a> DisplayTerm<'a> {
    /// The term with what its id stands for.
    pub(crate) const fn new(term: TermId, names: Names<'a>) -> DisplayTerm<'a> {
        DisplayTerm { term, names }
    }
}

// A derive would print the whole dictionary.
/// Shows the term.
impl fmt::Debug for DisplayTerm<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DisplayTerm").field("term", &self.term).finish_non_exhaustive()
    }
}

impl fmt::Display for DisplayTerm<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.names.write_term(self.term, f)
    }
}

/// Writes one term, with a label of the caller for a blank node. It is `Send` and `Sync` if the closure is.
/// [`TermId::display_with`] returns it.
///
/// ```
/// use lekton_rdf::Document;
///
/// let mut document = Document::new();
/// let node = document.fresh_blank()?;
/// let text = node.display_with(&document, |_| Some("node"));
/// assert_eq!(text.to_string(), "_:node");
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct DisplayTermWith<'a, F> {
    /// The term to write.
    term: TermId,
    /// What the ids stand for.
    names: Names<'a>,
    /// Gives a blank node its label, without the leading `_:`.
    label: F,
}

impl<'a, F> DisplayTermWith<'a, F> {
    /// The term with what its id stands for and the labels of the caller.
    pub(crate) const fn new(term: TermId, names: Names<'a>, label: F) -> DisplayTermWith<'a, F> {
        DisplayTermWith { term, names, label }
    }
}

// A closure has no `Debug`, and a derive would print the whole dictionary.
/// Shows the term.
impl<F> fmt::Debug for DisplayTermWith<'_, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DisplayTermWith").field("term", &self.term).finish_non_exhaustive()
    }
}

impl<F, L> fmt::Display for DisplayTermWith<'_, F>
where
    F: Fn(TermId) -> Option<L>,
    L: AsRef<str>,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.names.write_term_with(self.term, &self.label, f)
    }
}

/// Writes one statement without a line end. [`Quad::display`] and [`Triple::display`](crate::Triple::display) return it.
///
/// ```
/// use lekton_rdf::{Dictionary, Triple, vocab};
///
/// let triple = Triple::new(vocab::rdf::NIL, vocab::rdf::TYPE, vocab::rdf::LIST)?;
/// assert!(
///     triple
///         .display(&Dictionary::new())
///         .to_string()
///         .ends_with("#List> .")
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct DisplayQuad<'a> {
    /// The statement to write.
    quad: Quad,
    /// What its ids stand for.
    names: Names<'a>,
}

impl<'a> DisplayQuad<'a> {
    /// The statement with what its ids stand for.
    pub(crate) const fn new(quad: Quad, names: Names<'a>) -> DisplayQuad<'a> {
        DisplayQuad { quad, names }
    }
}

// A derive would print the whole dictionary.
/// Shows the quad.
impl fmt::Debug for DisplayQuad<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DisplayQuad").field("quad", &self.quad).finish_non_exhaustive()
    }
}

impl fmt::Display for DisplayQuad<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.names.write_statement(self.quad, f)
    }
}

/// Writes one statement without a line end, with labels of the caller for its blank nodes. It is `Send` and `Sync` if the
/// closure is. [`Quad::display_with`] and [`Triple::display_with`](crate::Triple::display_with) return it.
///
/// ```
/// use lekton_rdf::{Document, vocab};
///
/// let mut document = Document::new();
/// let node = document.fresh_blank()?;
/// document.add(node, vocab::rdf::TYPE, vocab::rdf::LIST)?;
/// for quad in &document {
///     println!("{}", quad.display_with(&document, |_| Some("node")));
/// }
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct DisplayQuadWith<'a, F> {
    /// The statement to write.
    quad: Quad,
    /// What its ids stand for.
    names: Names<'a>,
    /// Gives a blank node its label, without the leading `_:`.
    label: F,
}

impl<'a, F> DisplayQuadWith<'a, F> {
    /// The statement with what its ids stand for and the labels of the caller.
    pub(crate) const fn new(quad: Quad, names: Names<'a>, label: F) -> DisplayQuadWith<'a, F> {
        DisplayQuadWith { quad, names, label }
    }
}

// A closure has no `Debug`, and a derive would print the whole dictionary.
/// Shows the quad.
impl<F> fmt::Debug for DisplayQuadWith<'_, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DisplayQuadWith").field("quad", &self.quad).finish_non_exhaustive()
    }
}

impl<F, L> fmt::Display for DisplayQuadWith<'_, F>
where
    F: Fn(TermId) -> Option<L>,
    L: AsRef<str>,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.names.write_statement_with(self.quad, &self.label, f)
    }
}

/// Writes one graph as N-Triples, with a line for each triple. [`GraphView::display`] returns it.
///
/// ```
/// use lekton_rdf::Document;
///
/// let document = Document::new();
/// for graph in document.graphs() {
///     println!("{}", graph.display(&document));
/// }
/// ```
#[derive(Clone, Copy)]
pub struct DisplayGraph<'a> {
    /// The graph to write.
    graph: GraphView<'a>,
    /// What its ids stand for.
    names: Names<'a>,
}

impl<'a> DisplayGraph<'a> {
    /// The graph with what its ids stand for.
    pub(crate) const fn new(graph: GraphView<'a>, names: Names<'a>) -> DisplayGraph<'a> {
        DisplayGraph { graph, names }
    }
}

// A derive would print the whole dictionary.
/// Shows the graph.
impl fmt::Debug for DisplayGraph<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DisplayGraph").field("graph", &self.graph).finish_non_exhaustive()
    }
}

impl fmt::Display for DisplayGraph<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for quad in self.graph {
            // N-Triples has no place for the name of the graph.
            self.names.write_statement(quad.triple().into(), f)?;
            f.write_str("\n")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
