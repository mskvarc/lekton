//! What a pattern asks of one position.

use crate::{GraphName, TermId};

/// What a [`Pattern`](crate::Pattern) asks of the subject, the predicate or the object. [`GraphSlot`] is the one for the graph.
///
/// Most patterns never name this type, because the setters of [`Pattern`](crate::Pattern) take a term. [`Slot::Var`] says that several
/// positions hold the same term.
///
/// The enum is non-exhaustive, because a pattern may learn to ask for more.
///
/// ```
/// use lekton_rdf::{Dataset, Pattern, Slot};
///
/// // Statements that relate a resource to itself.
/// let loops = Pattern::ANY.subject(Slot::Var(0)).object(Slot::Var(0));
/// assert_eq!(Dataset::new().scan(loops).count(), 0);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[non_exhaustive]
pub enum Slot {
    /// Any term.
    Any,
    /// Exactly this term.
    Is(TermId),
    /// The same term as in every other position with the same number, a [`GraphSlot::Var`] included. A number that stands
    /// in no other position equals [`Any`](Slot::Any).
    Var(u8),
}

/// What a [`Pattern`](crate::Pattern) asks of the graph that holds a statement.
///
/// [`Pattern::graph`](crate::Pattern::graph) takes a graph name and [`Pattern::default_graph`](crate::Pattern::default_graph)
/// takes nothing, so this type is named only to ask for every named graph or for a graph whose name stands in another
/// position too.
///
/// The enum is non-exhaustive, because a pattern may learn to ask for more.
///
/// ```
/// use lekton_rdf::{Document, GraphSlot, Pattern, Slot};
///
/// let document = Document::new();
///
/// // Statements in any graph but the default graph.
/// let named = document.scan(Pattern::ANY.graph(GraphSlot::AnyNamed));
/// println!("{} statements are in named graphs", named.count());
///
/// // Statements whose subject is the graph that holds them.
/// let about_own_graph = Pattern::ANY.subject(Slot::Var(0)).graph(GraphSlot::Var(0));
/// for quad in document.scan(about_own_graph) {
///     println!("{}", quad.display(&document));
/// }
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[non_exhaustive]
pub enum GraphSlot {
    /// Any graph, the default graph included.
    Any,
    /// Exactly the default graph.
    Default,
    /// Any named graph, which is every graph but the default graph.
    AnyNamed,
    /// Exactly the named graph of this name.
    Is(TermId),
    /// The named graph whose name is the term in every other position with the same number, which is never the default
    /// graph. A number that stands in no other position equals [`Any`](GraphSlot::Any), the default graph included.
    Var(u8),
}

/// Exactly this term.
impl From<TermId> for Slot {
    fn from(term: TermId) -> Slot {
        Slot::Is(term)
    }
}

/// The named graph of this name.
impl From<TermId> for GraphSlot {
    fn from(name: TermId) -> GraphSlot {
        GraphSlot::Is(name)
    }
}

/// Exactly this graph.
impl From<GraphName> for GraphSlot {
    fn from(graph: GraphName) -> GraphSlot {
        match graph {
            GraphName::Default => GraphSlot::Default,
            GraphName::Named(name) => GraphSlot::Is(name),
        }
    }
}

impl Slot {
    /// Whether a term can stand here, apart from what a variable asks of it.
    pub(crate) fn accepts(self, term: TermId) -> bool {
        match self {
            Slot::Any | Slot::Var(_) => true,
            Slot::Is(expected) => term == expected,
        }
    }

    /// The number of a variable.
    pub(crate) const fn variable(self) -> Option<u8> {
        match self {
            Slot::Var(variable) => Some(variable),
            Slot::Any | Slot::Is(_) => None,
        }
    }
}

impl GraphSlot {
    /// Whether a graph can stand here, apart from what a variable asks of it.
    pub(crate) fn accepts(self, graph: GraphName) -> bool {
        match self {
            GraphSlot::Any | GraphSlot::Var(_) => true,
            GraphSlot::Default => graph == GraphName::Default,
            GraphSlot::AnyNamed => graph != GraphName::Default,
            GraphSlot::Is(name) => graph == GraphName::Named(name),
        }
    }
}
