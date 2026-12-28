//! A statement of one graph.

use crate::{
    GraphName,
    Position,
    PositionError,
    Quad,
    TermId,
    display::{DisplayQuad, DisplayQuadWith, Names},
    statement::check_position,
};

/// An RDF triple (RDF 1.1 Concepts section 3.1).
///
/// The subject is an IRI or a blank node, the predicate is an IRI, and the object is any term. [`Triple::new`] checks
/// this, so a triple that breaks the rule cannot exist and nothing that takes a triple has to refuse one.
///
/// A triple does not name a graph. Every method that takes a [`Quad`] takes a triple too, which then means the statement of the
/// default graph. What is read from a dataset are quads, also from one of its graphs, so a triple comes only from a program
/// that made one or asked for [`Quad::triple`]. [`in_graph`](Triple::in_graph) gives the quad of any graph.
///
/// The order is that of the ids, so it is not the order of the text and not the canonical order.
///
/// A `Triple` has no `Display`, because its text needs the terms. [`display`](Triple::display) writes it, as in
/// `triple.display(&document)`.
///
/// ```
/// use lekton_rdf::{Document, Triple};
///
/// let mut document = Document::new();
/// let alice = document.iri("http://example.com/alice")?;
/// let knows = document.iri("http://xmlns.com/foaf/0.1/knows")?;
/// let bob = document.iri("http://example.com/bob")?;
/// document.insert(Triple::new(alice, knows, bob)?)?;
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Triple {
    /// An IRI or a blank node.
    subject: TermId,
    /// An IRI.
    predicate: TermId,
    /// Any term.
    object: TermId,
}

impl Triple {
    /// Makes a triple of three terms of one dictionary.
    ///
    /// ```
    /// use lekton_rdf::{Document, Position, TermKind, Triple, vocab};
    ///
    /// let mut document = Document::new();
    /// let name = document.string("Alice")?;
    /// let person = document.iri("http://xmlns.com/foaf/0.1/Person")?;
    ///
    /// let refused = Triple::new(name, vocab::rdf::TYPE, person).err();
    /// assert_eq!(
    ///     refused.map(|error| error.position()),
    ///     Some(Position::Subject)
    /// );
    /// assert_eq!(refused.map(|error| error.found()), Some(TermKind::Literal));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The subject is a literal, or the predicate is not an IRI. The error names the first such position.
    pub const fn new(subject: TermId, predicate: TermId, object: TermId) -> Result<Triple, PositionError> {
        if let Err(error) = check_position(Position::Subject, subject) {
            return Err(error);
        }
        if let Err(error) = check_position(Position::Predicate, predicate) {
            return Err(error);
        }
        if let Err(error) = check_position(Position::Object, object) {
            return Err(error);
        }
        Ok(Triple { subject, predicate, object })
    }

    /// The triple of terms whose positions were checked before.
    pub(crate) const fn from_checked(subject: TermId, predicate: TermId, object: TermId) -> Triple {
        Triple { subject, predicate, object }
    }

    /// The triple with every term replaced by one of the same kind, or the first term that has no replacement.
    pub(crate) fn replace_terms(self, mut replacement: impl FnMut(TermId) -> Option<TermId>) -> Result<Triple, TermId> {
        let mut replace = |term| replacement(term).ok_or(term);
        Ok(Triple {
            subject: replace(self.subject)?,
            predicate: replace(self.predicate)?,
            object: replace(self.object)?,
        })
    }

    /// The subject, an IRI or a blank node.
    ///
    /// ```
    /// use lekton_rdf::{Triple, vocab};
    ///
    /// let triple = Triple::new(vocab::rdfs::LABEL, vocab::rdf::TYPE, vocab::rdf::PROPERTY)?;
    /// assert_eq!(triple.subject(), vocab::rdfs::LABEL);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn subject(self) -> TermId {
        self.subject
    }

    /// The predicate, an IRI.
    ///
    /// ```
    /// use lekton_rdf::{Triple, vocab};
    ///
    /// let triple = Triple::new(vocab::rdfs::LABEL, vocab::rdf::TYPE, vocab::rdf::PROPERTY)?;
    /// assert_eq!(triple.predicate(), vocab::rdf::TYPE);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn predicate(self) -> TermId {
        self.predicate
    }

    /// The object, any term.
    ///
    /// ```
    /// use lekton_rdf::{Triple, vocab};
    ///
    /// let triple = Triple::new(vocab::rdfs::LABEL, vocab::rdf::TYPE, vocab::rdf::PROPERTY)?;
    /// assert_eq!(triple.object(), vocab::rdf::PROPERTY);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn object(self) -> TermId {
        self.object
    }

    /// The same statement in a graph, which is given as a term that names one or as the [`GraphName`] of a quad or of another
    /// graph.
    ///
    /// ```
    /// use lekton_rdf::{Document, GraphName, Quad, Triple, vocab};
    ///
    /// let mut document = Document::new();
    /// let graph = document.iri("http://example.com/graph")?;
    /// let triple = Triple::new(vocab::rdfs::LABEL, vocab::rdf::TYPE, vocab::rdf::PROPERTY)?;
    /// document.insert(triple.in_graph(graph)?)?;
    /// assert!(document.graph(graph).contains(triple));
    /// assert_eq!(triple.in_graph(GraphName::Default)?, Quad::from(triple));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The graph name is a literal.
    pub fn in_graph(self, graph: impl Into<GraphName>) -> Result<Quad, PositionError> {
        let graph = graph.into();
        if let GraphName::Named(name) = graph {
            check_position(Position::Graph, name)?;
        }
        Ok(Quad::of_checked(self, graph))
    }

    /// The triple as N-Triples, spelled as canonical N-Quads prescribes and without a line end.
    ///
    /// `names` is what the ids belong to, which is `&document`, `&dictionary` or a [`DatasetView`](crate::DatasetView), as
    /// [`Quad::display`] describes.
    ///
    /// ```
    /// use lekton_rdf::{Document, Triple, vocab};
    ///
    /// let mut document = Document::new();
    /// let colours = document.blank("colours")?;
    /// let triple = Triple::new(colours, vocab::rdf::REST, vocab::rdf::NIL)?;
    /// let line = triple.display(&document).to_string();
    /// assert!(line.starts_with("_:colours "));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn display<'a>(self, names: impl Into<Names<'a>>) -> DisplayQuad<'a> {
        Quad::from(self).display(names)
    }

    /// The triple as [`display`](Triple::display) writes it, with labels of the caller for its blank nodes.
    ///
    /// `label` returns a label without the leading `_:`, or `None` for a node that keeps the label that
    /// [`display`](Triple::display) writes. [`Quad::display_with`] says how nodes with similar labels are told apart, and which
    /// labels to give.
    ///
    /// ```
    /// use lekton_rdf::{Dictionary, Triple, vocab};
    ///
    /// let mut dictionary = Dictionary::new();
    /// let colours = dictionary.fresh_blank()?;
    /// let triple = Triple::new(colours, vocab::rdf::REST, vocab::rdf::NIL)?;
    ///
    /// let line = triple.display_with(&dictionary, |_| Some("colours"));
    /// assert!(line.to_string().starts_with("_:colours "));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn display_with<'a, F, L>(self, names: impl Into<Names<'a>>, label: F) -> DisplayQuadWith<'a, F>
    where
        F: Fn(TermId) -> Option<L>,
        L: AsRef<str>,
    {
        Quad::from(self).display_with(names, label)
    }
}
