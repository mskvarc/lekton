//! Asking a document for quads, terms and graphs.

use crate::{
    Document,
    GraphName,
    GraphView,
    Pattern,
    Quad,
    iter::{Graphs, Scan, Terms},
};

impl Document {
    /// The number of quads in all graphs.
    ///
    /// ```
    /// use lekton_rdf::{Document, vocab};
    ///
    /// let mut document = Document::new();
    /// document.add(vocab::rdf::NIL, vocab::rdf::TYPE, vocab::rdf::LIST)?;
    /// assert_eq!(document.len(), 1);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn len(&self) -> usize {
        self.dataset.len()
    }

    /// Whether the document has no quad. It can still have terms.
    ///
    /// ```
    /// use lekton_rdf::Document;
    ///
    /// assert!(Document::new().is_empty());
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.dataset.is_empty()
    }

    /// Whether the document holds a quad, or a [`Triple`](crate::Triple) in the default graph.
    /// [`GraphView::contains`] asks any graph for a triple.
    ///
    /// ```
    /// use lekton_rdf::{Document, Quad};
    ///
    /// fn is_new(document: &Document, quad: Quad) -> bool {
    ///     !document.contains(quad)
    /// }
    /// ```
    #[must_use]
    pub fn contains(&self, statement: impl Into<Quad>) -> bool {
        self.dataset.contains(statement)
    }

    /// Every quad of every graph, each once. `for quad in &document` does the same.
    ///
    /// ```
    /// use lekton_rdf::{Document, GraphName};
    ///
    /// fn count_named(document: &Document) -> usize {
    ///     document
    ///         .iter()
    ///         .filter(|quad| quad.graph() != GraphName::Default)
    ///         .count()
    /// }
    /// assert_eq!(count_named(&Document::new()), 0);
    /// ```
    #[must_use]
    pub fn iter(&self) -> Scan<'_> {
        self.dataset.iter()
    }

    /// The quads that match a pattern, each once.
    ///
    /// ```
    /// use lekton_rdf::{Document, Pattern};
    ///
    /// fn print_about(document: &Document, iri: &str) {
    ///     let Some(subject) = document.get_iri(iri) else {
    ///         return;
    ///     };
    ///     for quad in document.scan(Pattern::ANY.subject(subject)) {
    ///         println!("{}", quad.display(document));
    ///     }
    /// }
    /// ```
    #[must_use]
    pub fn scan(&self, pattern: Pattern) -> Scan<'_> {
        self.dataset.scan(pattern)
    }

    /// The subjects of the quads that match a pattern, each once.
    ///
    /// ```
    /// use lekton_rdf::{Document, Pattern, vocab};
    ///
    /// fn print_instances(document: &Document, class: &str) {
    ///     let Some(class) = document.get_iri(class) else {
    ///         return;
    ///     };
    ///     for instance in document.subjects(Pattern::ANY.predicate(vocab::rdf::TYPE).object(class)) {
    ///         println!("{}", instance.display(document));
    ///     }
    /// }
    /// ```
    #[must_use]
    pub fn subjects(&self, pattern: Pattern) -> Terms<'_> {
        self.dataset.subjects(pattern)
    }

    /// The predicates of the quads that match a pattern, each once.
    ///
    /// ```
    /// use lekton_rdf::{Document, Pattern};
    ///
    /// fn print_properties(document: &Document, iri: &str) {
    ///     let Some(subject) = document.get_iri(iri) else {
    ///         return;
    ///     };
    ///     for property in document.predicates(Pattern::ANY.subject(subject)) {
    ///         println!("{}", property.display(document));
    ///     }
    /// }
    /// ```
    #[must_use]
    pub fn predicates(&self, pattern: Pattern) -> Terms<'_> {
        self.dataset.predicates(pattern)
    }

    /// The objects of the quads that match a pattern, each once.
    ///
    /// With a subject and a predicate, these are the values of one property of one resource.
    ///
    /// ```
    /// use lekton_rdf::{Document, Pattern, TermRef, vocab};
    ///
    /// fn label<'a>(document: &'a Document, iri: &str) -> Option<&'a str> {
    ///     let subject = document.get_iri(iri)?;
    ///     let labels = Pattern::ANY.subject(subject).predicate(vocab::rdfs::LABEL);
    ///     let label = document.objects(labels).next()?;
    ///     let literal = document.resolve(label).and_then(TermRef::as_literal)?;
    ///     Some(literal.lexical())
    /// }
    /// assert_eq!(label(&Document::new(), "http://example.com/alice"), None);
    /// ```
    #[must_use]
    pub fn objects(&self, pattern: Pattern) -> Terms<'_> {
        self.dataset.objects(pattern)
    }

    /// Every graph, with the default graph first.
    ///
    /// The default graph is there even if it is empty, because every RDF dataset has one. A named graph is there if it holds a
    /// triple.
    ///
    /// ```
    /// use lekton_rdf::{Document, GraphName};
    ///
    /// let document = Document::new();
    /// for graph in document.graphs() {
    ///     match graph.name() {
    ///         GraphName::Default => println!("the default graph has {} triples", graph.len()),
    ///         GraphName::Named(name) => {
    ///             println!("{} has {} triples", name.display(&document), graph.len());
    ///         }
    ///     }
    /// }
    /// ```
    #[must_use]
    pub fn graphs(&self) -> Graphs<'_> {
        self.dataset.graphs()
    }

    /// The graph without a name, which every document has. It can be empty.
    ///
    /// ```
    /// use lekton_rdf::Document;
    ///
    /// let document = Document::new();
    /// for quad in document.default_graph() {
    ///     println!("{}", quad.display(&document));
    /// }
    /// ```
    #[must_use]
    pub fn default_graph(&self) -> GraphView<'_> {
        self.dataset.default_graph()
    }

    /// The graph of this name. A name that no quad uses gives an empty graph.
    ///
    /// It takes a term that names a graph, or the [`GraphName`] of a quad or of another graph.
    ///
    /// ```
    /// use lekton_rdf::Document;
    ///
    /// fn size(document: &Document, name: &str) -> usize {
    ///     document
    ///         .get_iri(name)
    ///         .map_or(0, |name| document.graph(name).len())
    /// }
    /// assert_eq!(size(&Document::new(), "http://example.com/people"), 0);
    /// ```
    #[must_use]
    pub fn graph(&self, name: impl Into<GraphName>) -> GraphView<'_> {
        self.dataset.graph(name)
    }
}

impl<'a> IntoIterator for &'a Document {
    type Item = Quad;
    type IntoIter = Scan<'a>;

    fn into_iter(self) -> Scan<'a> {
        self.iter()
    }
}
