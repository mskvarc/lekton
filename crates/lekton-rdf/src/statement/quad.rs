//! A statement of a dataset.

use crate::{
    GraphName,
    Position,
    PositionError,
    TermId,
    Triple,
    display::{DisplayQuad, DisplayQuadWith, Names},
    iter::QuadTerms,
};

/// An RDF triple together with the graph that holds it, which is one statement of an RDF dataset (RDF 1.1 Concepts
/// section 4).
///
/// The name of a graph is an IRI or a blank node, and the default graph has none, as [`GraphName`] says. The other positions
/// follow the rules of [`Triple`]. [`Quad::new`] checks all four, so a quad that breaks them cannot exist.
///
/// The order is that of the ids, so it is not the order of the text and not the canonical order.
///
/// A `Quad` has no `Display`, because its text needs the terms. [`display`](Quad::display) writes it, as in
/// `quad.display(&document)`.
///
/// ```
/// use lekton_rdf::{Document, GraphName, Triple, vocab};
///
/// let mut document = Document::new();
/// let alice = document.iri("http://example.com/alice")?;
/// let text = document.string("Alice")?;
/// let people = document.iri("http://example.com/people")?;
///
/// let quad = Triple::new(alice, vocab::rdfs::LABEL, text)?.in_graph(people)?;
/// assert_eq!(quad.graph(), GraphName::Named(people));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Quad {
    /// The statement within its graph.
    triple: Triple,
    /// The graph that holds it, whose name is an IRI or a blank node.
    graph: GraphName,
}

impl Quad {
    /// Makes a quad of terms of one dictionary.
    ///
    /// The graph is a term that names one, or the [`GraphName`] of a quad or of another graph.
    ///
    /// ```
    /// use lekton_rdf::{Document, GraphName, Quad, vocab};
    ///
    /// let mut document = Document::new();
    /// let alice = document.iri("http://example.com/alice")?;
    /// let person = document.iri("http://xmlns.com/foaf/0.1/Person")?;
    /// let people = document.iri("http://example.com/people")?;
    ///
    /// let named = Quad::new(alice, vocab::rdf::TYPE, person, people)?;
    /// let unnamed = Quad::new(alice, vocab::rdf::TYPE, person, GraphName::Default)?;
    /// assert_ne!(named, unnamed);
    /// assert_eq!(named.triple(), unnamed.triple());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The subject or the graph name is a literal, or the predicate is not an IRI. The error names the first such
    /// position, in the order of the arguments.
    pub fn new(subject: TermId, predicate: TermId, object: TermId, graph: impl Into<GraphName>) -> Result<Quad, PositionError> {
        Triple::new(subject, predicate, object)?.in_graph(graph)
    }

    /// The quad of terms whose positions were checked before, or for which it does not matter that they were not.
    pub(crate) const fn from_checked(subject: TermId, predicate: TermId, object: TermId, graph: GraphName) -> Quad {
        Quad::of_checked(Triple::from_checked(subject, predicate, object), graph)
    }

    /// The quad of a triple in a graph whose name was checked before, or for which it does not matter that it was not.
    pub(crate) const fn of_checked(triple: Triple, graph: GraphName) -> Quad {
        Quad { triple, graph }
    }

    /// The term at a position, or `None` for the graph of a quad in the default graph.
    pub(crate) const fn term(self, position: Position) -> Option<TermId> {
        match position {
            Position::Subject => Some(self.triple.subject()),
            Position::Predicate => Some(self.triple.predicate()),
            Position::Object => Some(self.triple.object()),
            Position::Graph => self.graph.term(),
        }
    }

    /// The quad with every term replaced by one of the same kind, or the first term that has no replacement.
    pub(crate) fn replace_terms(self, mut replacement: impl FnMut(TermId) -> Option<TermId>) -> Result<Quad, TermId> {
        let triple = self.triple.replace_terms(&mut replacement)?;
        let graph = match self.graph {
            GraphName::Default => GraphName::Default,
            GraphName::Named(name) => GraphName::Named(replacement(name).ok_or(name)?),
        };
        Ok(Quad { triple, graph })
    }

    /// The subject, an IRI or a blank node.
    ///
    /// ```
    /// use lekton_rdf::{GraphName, Quad, vocab};
    ///
    /// let quad = Quad::new(
    ///     vocab::rdfs::LABEL,
    ///     vocab::rdf::TYPE,
    ///     vocab::rdf::PROPERTY,
    ///     GraphName::Default,
    /// )?;
    /// assert_eq!(quad.subject(), vocab::rdfs::LABEL);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn subject(self) -> TermId {
        self.triple.subject()
    }

    /// The predicate, an IRI.
    ///
    /// ```
    /// use lekton_rdf::{GraphName, Quad, vocab};
    ///
    /// let quad = Quad::new(
    ///     vocab::rdfs::LABEL,
    ///     vocab::rdf::TYPE,
    ///     vocab::rdf::PROPERTY,
    ///     GraphName::Default,
    /// )?;
    /// assert_eq!(quad.predicate(), vocab::rdf::TYPE);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn predicate(self) -> TermId {
        self.triple.predicate()
    }

    /// The object, any term.
    ///
    /// ```
    /// use lekton_rdf::{GraphName, Quad, vocab};
    ///
    /// let quad = Quad::new(
    ///     vocab::rdfs::LABEL,
    ///     vocab::rdf::TYPE,
    ///     vocab::rdf::PROPERTY,
    ///     GraphName::Default,
    /// )?;
    /// assert_eq!(quad.object(), vocab::rdf::PROPERTY);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn object(self) -> TermId {
        self.triple.object()
    }

    /// The graph that holds the statement.
    ///
    /// ```
    /// use lekton_rdf::{GraphName, Quad, vocab};
    ///
    /// let quad = Quad::new(
    ///     vocab::rdfs::LABEL,
    ///     vocab::rdf::TYPE,
    ///     vocab::rdf::PROPERTY,
    ///     GraphName::Default,
    /// )?;
    /// assert_eq!(quad.graph(), GraphName::Default);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn graph(self) -> GraphName {
        self.graph
    }

    /// The statement without its graph.
    ///
    /// Where a quad is taken, the triple then means the statement of the default graph. The quad itself keeps its graph.
    ///
    /// ```
    /// use lekton_rdf::{GraphName, Quad, Triple, vocab};
    ///
    /// let quad = Quad::new(
    ///     vocab::rdfs::LABEL,
    ///     vocab::rdf::TYPE,
    ///     vocab::rdf::PROPERTY,
    ///     GraphName::Default,
    /// )?;
    /// assert_eq!(
    ///     quad.triple(),
    ///     Triple::new(vocab::rdfs::LABEL, vocab::rdf::TYPE, vocab::rdf::PROPERTY)?
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn triple(self) -> Triple {
        self.triple
    }

    /// The terms of the quad as subject, predicate, object and, in a named graph, the graph name.
    ///
    /// ```
    /// use lekton_rdf::{GraphName, Quad, TermId, vocab};
    ///
    /// let quad = Quad::new(
    ///     vocab::rdfs::LABEL,
    ///     vocab::rdf::TYPE,
    ///     vocab::rdf::PROPERTY,
    ///     GraphName::Default,
    /// )?;
    /// let terms: Vec<TermId> = quad.terms().collect();
    /// assert_eq!(
    ///     terms,
    ///     [vocab::rdfs::LABEL, vocab::rdf::TYPE, vocab::rdf::PROPERTY]
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn terms(self) -> QuadTerms {
        QuadTerms::new(self)
    }

    /// The quad as N-Quads, spelled as canonical N-Quads prescribes and without a line end.
    ///
    /// `names` is what the ids belong to, which is `&document`, `&dictionary` or a [`DatasetView`](crate::DatasetView).
    /// [`Names`] lists everything that is taken. With a document, blank nodes have the labels of the file, and
    /// [`display_with`](Quad::display_with) says how nodes with similar labels are told apart. [`TermId::display`] says what a
    /// blank node without a label and a term that is not there are written as.
    ///
    /// ```
    /// use lekton_rdf::{Document, vocab};
    ///
    /// let mut document = Document::new();
    /// let colours = document.blank("colours")?;
    /// document.add(colours, vocab::rdf::REST, vocab::rdf::NIL)?;
    /// for quad in &document {
    ///     let line = quad.display(&document).to_string();
    ///     assert!(line.starts_with("_:colours "));
    /// }
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn display<'a>(self, names: impl Into<Names<'a>>) -> DisplayQuad<'a> {
        DisplayQuad::new(self, names.into())
    }

    /// The quad as [`display`](Quad::display) writes it, with labels of the caller for its blank nodes.
    ///
    /// `names` is what [`display`](Quad::display) takes. `label` returns a label without the leading `_:`, or `None` for a node
    /// that keeps the label that `display` writes. It is not asked for a node that is not there.
    ///
    /// ```
    /// use lekton_rdf::{Document, vocab};
    ///
    /// let mut document = Document::new();
    /// let (alice, bob) = (document.blank("alice")?, document.blank("bob")?);
    /// document.add(alice, vocab::rdf::VALUE, bob)?;
    /// for quad in &document {
    ///     let line = quad.display_with(&document, |blank| (blank == alice).then_some("someone"));
    ///     assert_eq!(
    ///         line.to_string(),
    ///         "_:someone <http://www.w3.org/1999/02/22-rdf-syntax-ns#value> _:bob ."
    ///     );
    /// }
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// Two nodes with different labels, or one with a label and one without, are never written alike. For this, `_` is appended
    /// to a label that would read like the one of a node without a label, such as `b1`. Every node of the dictionary counts
    /// here, also one that no quad uses. So write all quads of one text before the dictionary gets another node, because a new
    /// node can change how a label is written.
    ///
    /// Two nodes with the same label are written as one. That is also so if `label` gives a node the label that another one keeps,
    /// so give labels that the document does not have, or one to every node. A label that N-Quads does not allow is written as it
    /// is.
    #[must_use]
    pub fn display_with<'a, F, L>(self, names: impl Into<Names<'a>>, label: F) -> DisplayQuadWith<'a, F>
    where
        F: Fn(TermId) -> Option<L>,
        L: AsRef<str>,
    {
        DisplayQuadWith::new(self, names.into(), label)
    }
}

/// The quad of the default graph.
impl From<Triple> for Quad {
    fn from(triple: Triple) -> Quad {
        Quad {
            triple,
            graph: GraphName::Default,
        }
    }
}
