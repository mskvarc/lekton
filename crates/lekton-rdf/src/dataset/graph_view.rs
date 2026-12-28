//! One graph of a dataset.

use crate::{
    Dataset,
    GraphName,
    Pattern,
    Quad,
    Triple,
    display::{DisplayGraph, Names},
    iter::Scan,
};
use core::fmt;

/// One graph of a [`Dataset`], which is a set of triples (RDF 1.1 Concepts section 3).
///
/// [`Dataset::graph`] and [`Dataset::graphs`] give views. A view borrows the dataset and is cheap to copy.
///
/// The statements of a graph are read as quads, which name the graph. A quad that was found here can therefore be removed from
/// the dataset or added to another one and stays in its graph. [`Quad::triple`] gives the statement alone.
///
/// ```
/// use lekton_rdf::{Document, GraphView, vocab};
///
/// fn describe(graph: GraphView<'_>) -> usize {
///     graph
///         .iter()
///         .filter(|quad| quad.predicate() == vocab::rdf::TYPE)
///         .count()
/// }
///
/// let mut document = Document::new();
/// document.add(vocab::rdfs::LABEL, vocab::rdf::TYPE, vocab::rdf::PROPERTY)?;
/// assert_eq!(describe(document.default_graph()), 1);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct GraphView<'a> {
    /// The dataset that holds the graph.
    dataset: &'a Dataset,
    /// Which graph of the dataset it is.
    name: GraphName,
}

impl<'a> GraphView<'a> {
    /// The view of one graph.
    pub(crate) const fn new(dataset: &'a Dataset, name: GraphName) -> GraphView<'a> {
        GraphView { dataset, name }
    }

    /// Which graph of the dataset it is.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, GraphName};
    ///
    /// assert_eq!(Dataset::new().default_graph().name(), GraphName::Default);
    /// ```
    #[must_use]
    pub const fn name(self) -> GraphName {
        self.name
    }

    /// Whether the graph holds a triple.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Triple, vocab};
    ///
    /// let triple = Triple::new(vocab::rdfs::LABEL, vocab::rdf::TYPE, vocab::rdf::PROPERTY)?;
    /// let dataset = Dataset::from_iter([triple]);
    /// assert!(dataset.default_graph().contains(triple));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn contains(self, triple: Triple) -> bool {
        self.dataset.contains(Quad::of_checked(triple, self.name))
    }

    /// The number of triples in the graph.
    ///
    /// They are counted one by one, unlike the quads of [`Dataset::len`], so a program that needs the number often keeps it.
    /// [`is_empty`](GraphView::is_empty) stops at the first triple.
    ///
    /// ```
    /// use lekton_rdf::Dataset;
    ///
    /// assert_eq!(Dataset::new().default_graph().len(), 0);
    /// ```
    #[must_use]
    pub fn len(self) -> usize {
        self.iter().count()
    }

    /// Whether the graph holds no triple.
    ///
    /// ```
    /// use lekton_rdf::Dataset;
    ///
    /// assert!(Dataset::new().default_graph().is_empty());
    /// ```
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.iter().next().is_none()
    }

    /// Every statement of the graph, each once. `for quad in graph` does the same.
    ///
    /// ```
    /// use lekton_rdf::{Document, Quad, TermId};
    ///
    /// /// Moves the statements of one graph into another.
    /// fn rename_graph(document: &mut Document, from: TermId, to: TermId) -> anyhow::Result<()> {
    ///     let quads: Vec<Quad> = document.graph(from).iter().collect();
    ///     for quad in quads {
    ///         let moved = quad.triple().in_graph(to)?;
    ///         document.remove(quad);
    ///         document.insert(moved)?;
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn iter(self) -> Scan<'a> {
        self.scan(Pattern::ANY)
    }

    /// The statements of the graph that match a pattern, each once.
    ///
    /// They are the ones that [`Dataset::scan`] gives, and of those the ones in this graph. A pattern that asks for another
    /// graph therefore matches nothing.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Pattern, Quad, Triple, vocab};
    ///
    /// let dataset = Dataset::from_iter([Triple::new(
    ///     vocab::rdfs::LABEL,
    ///     vocab::rdf::TYPE,
    ///     vocab::rdf::PROPERTY,
    /// )?]);
    /// let types = dataset.default_graph().scan(
    ///     Pattern::ANY
    ///         .subject(vocab::rdfs::LABEL)
    ///         .predicate(vocab::rdf::TYPE),
    /// );
    /// assert_eq!(types.map(Quad::object).next(), Some(vocab::rdf::PROPERTY));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn scan(self, pattern: Pattern) -> Scan<'a> {
        match pattern.within_graph(self.name) {
            Some(pattern) => self.dataset.scan(pattern),
            None => self.dataset.scan_nothing(),
        }
    }

    /// The graph as N-Triples, one line for each triple, spelled as canonical N-Quads prescribes. The name of the graph is
    /// not written, because N-Triples has no place for it.
    ///
    /// `names` is what the ids belong to, which is `&document`, `&dictionary` or a [`DatasetView`](crate::DatasetView), as
    /// [`Quad::display`] describes.
    ///
    /// ```
    /// use lekton_rdf::{Document, vocab};
    ///
    /// let mut document = Document::new();
    /// let colours = document.blank("colours")?;
    /// document.add(colours, vocab::rdf::REST, vocab::rdf::NIL)?;
    /// let text = document.default_graph().display(&document).to_string();
    /// assert!(text.starts_with("_:colours "));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn display(self, names: impl Into<Names<'a>>) -> DisplayGraph<'a> {
        DisplayGraph::new(self, names.into())
    }
}

// A derive would print the whole dataset.
/// Shows the name and the number of triples.
impl fmt::Debug for GraphView<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GraphView")
            .field("name", &self.name)
            .field("triples", &self.len())
            .finish_non_exhaustive()
    }
}

impl<'a> IntoIterator for GraphView<'a> {
    type Item = Quad;
    type IntoIter = Scan<'a>;

    fn into_iter(self) -> Scan<'a> {
        self.iter()
    }
}
