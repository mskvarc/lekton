//! Which graph of a dataset holds a statement.

use crate::TermId;

/// Which graph of an RDF dataset is meant, the default graph or a named one (RDF 1.1 Concepts section 4).
///
/// [`Quad::graph`](crate::Quad::graph) and [`GraphView::name`](crate::GraphView::name) return it, and
/// [`Quad::new`](crate::Quad::new), [`Dataset::graph`](crate::Dataset::graph) and [`Pattern::graph`](crate::Pattern::graph)
/// take it.
///
/// An `Option<TermId>` does not convert into a graph name. The `None` of [`Document::get_iri`](crate::Document::get_iri)
/// means that the document does not have the name, and a statement meant for that graph does not belong into the default
/// graph.
///
/// The enum is exhaustive, because a dataset has no other graphs. The default graph comes first in its order.
///
/// ```
/// use lekton_rdf::{Document, GraphName};
///
/// let document = Document::new();
/// for graph in document.graphs() {
///     match graph.name() {
///         GraphName::Default => println!("the default graph"),
///         GraphName::Named(name) => println!("{}", name.display(&document)),
///     }
/// }
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum GraphName {
    /// The graph without a name, which every dataset has.
    Default,
    /// The graph with this name, which is an IRI or a blank node.
    Named(TermId),
}

impl GraphName {
    /// The term that names the graph, or `None` for the default graph.
    ///
    /// ```
    /// use lekton_rdf::{GraphName, vocab};
    ///
    /// assert_eq!(GraphName::Default.term(), None);
    /// assert_eq!(
    ///     GraphName::Named(vocab::rdf::NIL).term(),
    ///     Some(vocab::rdf::NIL)
    /// );
    /// ```
    #[must_use]
    pub const fn term(self) -> Option<TermId> {
        match self {
            GraphName::Default => None,
            GraphName::Named(name) => Some(name),
        }
    }
}

/// The graph with this name.
impl From<TermId> for GraphName {
    fn from(name: TermId) -> GraphName {
        GraphName::Named(name)
    }
}
