//! The iterator over the graphs of a dataset.

use crate::{Dataset, GraphSlot, GraphView, Pattern, Position, iter::Terms};
use core::{fmt, iter::FusedIterator};

/// The graphs of a dataset, the default graph first. [`Dataset::graphs`] returns it.
///
/// ```
/// use lekton_rdf::{Dataset, GraphName};
///
/// let dataset = Dataset::new();
/// let names: Vec<_> = dataset.graphs().map(|graph| graph.name()).collect();
/// assert_eq!(names, [GraphName::Default]);
/// ```
#[derive(Clone)]
pub struct Graphs<'a> {
    /// The dataset.
    dataset: &'a Dataset,
    /// The default graph, until it was given.
    default_graph: Option<GraphView<'a>>,
    /// The names of the named graphs that are left.
    names: Terms<'a>,
}

impl<'a> Graphs<'a> {
    /// Every graph of a dataset.
    pub(crate) fn new(dataset: &'a Dataset) -> Graphs<'a> {
        Graphs {
            dataset,
            default_graph: Some(dataset.default_graph()),
            names: dataset.terms(Position::Graph, Pattern::ANY.graph(GraphSlot::AnyNamed)),
        }
    }
}

impl<'a> Iterator for Graphs<'a> {
    type Item = GraphView<'a>;

    fn next(&mut self) -> Option<GraphView<'a>> {
        self.default_graph.take().or_else(|| self.names.next().map(|name| self.dataset.graph(name)))
    }
}

impl FusedIterator for Graphs<'_> {}

/// Shows nothing of the graphs.
impl fmt::Debug for Graphs<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Graphs").finish_non_exhaustive()
    }
}
