//! Adding and removing the quads of a document.

use crate::{Document, GraphName, Pattern, Quad, TermError, TermId, Triple};
use alloc::vec::Vec;

impl Document {
    /// Adds a statement to the default graph, and says whether it is new.
    ///
    /// The terms are added before this call and not among its arguments. [`add_to_graph`](Document::add_to_graph) adds a
    /// statement to a named graph, and [`insert`](Document::insert) takes a [`Triple`] or a [`Quad`].
    ///
    /// ```
    /// use lekton_rdf::Document;
    ///
    /// let mut document = Document::new();
    /// let alice = document.iri("http://example.com/alice")?;
    /// let knows = document.iri("http://xmlns.com/foaf/0.1/knows")?;
    /// let bob = document.iri("http://example.com/bob")?;
    /// assert!(document.add(alice, knows, bob)?);
    /// assert!(!document.add(alice, knows, bob)?);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// - [`InvalidPosition`](crate::TermErrorKind::InvalidPosition): the subject is a literal, or the predicate is not an IRI.
    /// - [`UnknownTerm`](crate::TermErrorKind::UnknownTerm): a term is not in this document, as when it comes from another one.
    pub fn add(&mut self, subject: TermId, predicate: TermId, object: TermId) -> Result<bool, TermError> {
        self.insert(Triple::new(subject, predicate, object)?)
    }

    /// Adds a statement to a named graph, and says whether it is new.
    ///
    /// The terms stand in the order of a line of N-Quads, with the graph at the end. The graph is a term that names one, or the
    /// [`GraphName`] of a quad or of another graph. As with [`add`](Document::add), the terms are added before this call.
    ///
    /// ```
    /// use lekton_rdf::Document;
    ///
    /// let mut document = Document::new();
    /// let alice = document.iri("http://example.com/alice")?;
    /// let knows = document.iri("http://xmlns.com/foaf/0.1/knows")?;
    /// let bob = document.iri("http://example.com/bob")?;
    /// let friends = document.iri("http://example.com/friends")?;
    /// assert!(document.add_to_graph(alice, knows, bob, friends)?);
    /// assert_eq!(document.graph(friends).len(), 1);
    /// assert!(document.default_graph().is_empty());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// - [`InvalidPosition`](crate::TermErrorKind::InvalidPosition): the subject or the graph name is a literal, or the predicate
    ///   is not an IRI.
    /// - [`UnknownTerm`](crate::TermErrorKind::UnknownTerm): a term is not in this document, as when it comes from another one.
    pub fn add_to_graph(&mut self, subject: TermId, predicate: TermId, object: TermId, graph: impl Into<GraphName>) -> Result<bool, TermError> {
        self.insert(Quad::new(subject, predicate, object, graph.into())?)
    }

    /// Adds a quad, or a [`Triple`] to the default graph, and says whether it is new.
    ///
    /// [`add`](Document::add) and [`add_to_graph`](Document::add_to_graph) make the statement of its terms. Many statements whose
    /// terms are all there are added at once with [`insert_all`](Document::insert_all).
    ///
    /// ```
    /// use lekton_rdf::{Document, TermErrorKind, Triple, vocab};
    ///
    /// let mut document = Document::new();
    /// let alice = document.iri("http://example.com/alice")?;
    /// let person = document.iri("http://xmlns.com/foaf/0.1/Person")?;
    /// let triple = Triple::new(alice, vocab::rdf::TYPE, person)?;
    /// assert!(document.insert(triple)?);
    /// assert!(!document.insert(triple)?);
    ///
    /// // An empty document has none of these terms.
    /// let refused = Document::new().insert(triple).err();
    /// assert_eq!(
    ///     refused.map(|error| error.kind()),
    ///     Some(TermErrorKind::UnknownTerm)
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A term of the statement is not in this document ([`UnknownTerm`](crate::TermErrorKind::UnknownTerm)), as
    /// when the statement comes from another one. [`merge`](Document::merge) takes over the statements of another document
    /// with their terms.
    pub fn insert(&mut self, statement: impl Into<Quad>) -> Result<bool, TermError> {
        let quad = statement.into();
        self.dictionary.check_quad(quad)?;
        Ok(self.dataset.insert(quad))
    }

    /// Adds many quads, or many triples to the default graph, and says how many of them are new.
    ///
    /// ```
    /// use lekton_rdf::{Document, Triple, vocab};
    ///
    /// let mut document = Document::new();
    /// let colours = document.fresh_blank()?;
    /// let red = document.iri("http://example.com/red")?;
    /// let added = document.insert_all([
    ///     Triple::new(colours, vocab::rdf::FIRST, red)?,
    ///     Triple::new(colours, vocab::rdf::REST, vocab::rdf::NIL)?,
    /// ])?;
    /// assert_eq!(added, 2);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// The iterator cannot add terms to this document while it runs. A program that makes the terms of each statement as it
    /// goes along calls [`add`](Document::add) in a loop.
    ///
    /// ```
    /// use lekton_rdf::{Document, vocab};
    ///
    /// let mut document = Document::new();
    /// let alice = document.iri("http://example.com/alice")?;
    /// for name in ["Alice", "Ali"] {
    ///     let text = document.string(name)?;
    ///     document.add(alice, vocab::rdfs::LABEL, text)?;
    /// }
    /// assert_eq!(document.len(), 2);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A term of a statement is not in this document ([`UnknownTerm`](crate::TermErrorKind::UnknownTerm)). None of
    /// the statements is added then.
    pub fn insert_all<S: Into<Quad>>(&mut self, statements: impl IntoIterator<Item = S>) -> Result<usize, TermError> {
        let quads = self.known_quads(statements)?;
        let before = self.dataset.len();
        self.dataset.extend(quads);
        Ok(self.dataset.len() - before)
    }

    /// The statements as quads, if this document has the terms of all of them.
    pub(super) fn known_quads<S: Into<Quad>>(&self, statements: impl IntoIterator<Item = S>) -> Result<Vec<Quad>, TermError> {
        let known = |statement: S| {
            let quad = statement.into();
            self.dictionary.check_quad(quad).map(|()| quad)
        };
        statements.into_iter().map(known).collect()
    }

    /// Removes a quad, and says whether it was there. Its terms stay in the dictionary until the document is
    /// [compacted](Document::compact).
    ///
    /// A [`Triple`] means the statement of the default graph, also when it was read from a named one, because it does not say
    /// where it came from. [`Triple::in_graph`] gives the quad of a named graph.
    ///
    /// ```
    /// use lekton_rdf::{Document, Triple, vocab};
    ///
    /// let mut document = Document::new();
    /// let empty_list = Triple::new(vocab::rdf::NIL, vocab::rdf::TYPE, vocab::rdf::LIST)?;
    /// document.insert(empty_list)?;
    /// assert!(document.remove(empty_list));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    pub fn remove(&mut self, statement: impl Into<Quad>) -> bool {
        self.dataset.remove(statement)
    }

    /// Removes every quad that matches a pattern, and says how many there were. Their terms stay in the dictionary
    /// until the document is [compacted](Document::compact).
    ///
    /// ```
    /// use lekton_rdf::{Document, Pattern, vocab};
    ///
    /// let mut document = Document::new();
    /// document.add(vocab::rdf::NIL, vocab::rdf::TYPE, vocab::rdf::LIST)?;
    /// assert_eq!(
    ///     document.remove_matching(Pattern::ANY.predicate(vocab::rdf::TYPE)),
    ///     1
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    pub fn remove_matching(&mut self, pattern: Pattern) -> usize {
        self.dataset.remove_matching(pattern)
    }
}
