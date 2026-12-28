//! Taking a part of a document out into one of its own.

use crate::{Dataset, Document, Quad, Remap, TermError};

impl Document {
    /// A new document with some statements of this one, and with only the terms that they use.
    ///
    /// The statements come from a query of this document, such as [`scan`](Document::scan) or a [`graph`](Document::graph), and
    /// stay in their graphs. Statements of several queries are put together with [`Iterator::chain`], and one that comes twice is
    /// there once.
    ///
    /// ```
    /// use lekton_rdf::{Document, Pattern, vocab};
    ///
    /// let mut document = Document::new();
    /// let (alice, bob) = (document.blank("alice")?, document.blank("bob")?);
    /// for (person, name) in [(alice, "Alice"), (bob, "Bob")] {
    ///     let name = document.string(name)?;
    ///     document.add(person, vocab::rdfs::LABEL, name)?;
    /// }
    ///
    /// let (about_alice, ids) = document.extract(document.scan(Pattern::ANY.subject(alice)))?;
    /// assert_eq!(about_alice.len(), 1);
    /// assert_eq!(about_alice.get_blank("alice"), ids.term(alice));
    /// assert_eq!(ids.term(bob), None);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// Each graph of a document becomes a document of its own in the same way. Triples go to the default graph, so with
    /// [`Quad::triple`] the new documents have no named graphs.
    ///
    /// ```
    /// use lekton_rdf::{Document, Quad, TermError};
    ///
    /// fn split(document: &Document) -> Result<Vec<Document>, TermError> {
    ///     let graphs = document
    ///         .graphs()
    ///         .map(|graph| graph.iter().map(Quad::triple));
    ///     graphs
    ///         .map(|triples| Ok(document.extract(triples)?.0))
    ///         .collect()
    /// }
    /// ```
    ///
    /// The terms get new ids. An id that was taken from this document has to go through the [`Remap`] before it is used with the
    /// new one. The new document keeps its quads in the same orders ([`Indexes`](crate::Indexes)).
    ///
    /// A blank node keeps its label and becomes a node of the new document, which [`merge`](Document::merge) does not join with
    /// the old one again. What else this document says about a blank node of the statements is not taken along.
    ///
    /// # Errors
    ///
    /// A term of a statement is not in this document ([`UnknownTerm`](crate::TermErrorKind::UnknownTerm)), as when the statement
    /// comes from another one.
    pub fn extract<S: Into<Quad>>(&self, statements: impl IntoIterator<Item = S>) -> Result<(Document, Remap), TermError> {
        let quads = self.known_quads(statements)?;
        self.with_only(quads.iter().copied())
    }

    /// A new document of some quads, whose terms this one has, and the new id of each term.
    pub(super) fn with_only(&self, quads: impl Iterator<Item = Quad> + Clone) -> Result<(Document, Remap), TermError> {
        let (dictionary, ids) = self.dictionary.compact(quads.clone().flat_map(Quad::terms))?;
        let part = Document {
            dictionary,
            dataset: Dataset::with_quads(self.dataset.indexes(), &ids.quads(quads)?),
            blank_scope: ids.blank_scope(&self.blank_scope)?,
        };
        Ok((part, ids))
    }
}
