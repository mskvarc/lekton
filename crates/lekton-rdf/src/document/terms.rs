//! Adding terms to a document. What a term may hold is said here, and the methods of the same names of
//! [`Dictionary`](crate::Dictionary) refer to it.

use crate::{Document, LanguageTag, TermError, TermId, vocab::xsd};

impl Document {
    /// Adds an IRI, or finds the one that is there.
    ///
    /// The text is an IRI with a scheme (RFC 3987 section 2.2), without the angle brackets of N-Quads and with nothing
    /// escaped. IRIs are compared as text and never normalized, so `http://example.com` and `http://example.com/` are
    /// two terms. A prefixed name such as `foaf:name` is accepted too, because it is an IRI with the scheme `foaf`, and it does not
    /// stand for the IRI that the prefix abbreviates elsewhere.
    ///
    /// A term does not change what the document says until a quad uses it. [`get_iri`](Document::get_iri) finds an IRI without
    /// adding it, which is what a query needs.
    ///
    /// ```
    /// use lekton_rdf::Document;
    ///
    /// let mut document = Document::new();
    /// let alice = document.iri("http://example.com/alice")?;
    /// assert_eq!(document.iri("http://example.com/alice")?, alice);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The text is not an IRI, or has no scheme ([`InvalidIri`](crate::TermErrorKind::InvalidIri)), or the
    /// dictionary is full ([`Capacity`](crate::TermErrorKind::Capacity)).
    pub fn iri(&mut self, iri: &str) -> Result<TermId, TermError> {
        self.dictionary.iri(iri)
    }

    /// The blank node that a label names in this document, which is added at the first use of the label.
    ///
    /// The label is the text after `_:` and follows the `BLANK_NODE_LABEL` production of RDF 1.1 N-Triples,
    /// without the colon, which erratum 30 of RDF 1.1 takes out.
    ///
    /// ```
    /// use lekton_rdf::Document;
    ///
    /// let mut document = Document::new();
    /// let alice = document.blank("alice")?;
    /// assert_eq!(document.blank("alice")?, alice);
    /// assert_ne!(document.blank("bob")?, alice);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// - [`InvalidBlankLabel`](crate::TermErrorKind::InvalidBlankLabel): the label breaks the grammar.
    /// - [`Capacity`](crate::TermErrorKind::Capacity): the dictionary is full.
    pub fn blank(&mut self, label: &str) -> Result<TermId, TermError> {
        self.dictionary.blank(&mut self.blank_scope, label)
    }

    /// Adds a blank node without a label, which no other call returns.
    ///
    /// ```
    /// use lekton_rdf::Document;
    ///
    /// let mut document = Document::new();
    /// assert_ne!(document.fresh_blank()?, document.fresh_blank()?);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The dictionary is full ([`Capacity`](crate::TermErrorKind::Capacity)).
    pub fn fresh_blank(&mut self) -> Result<TermId, TermError> {
        self.dictionary.fresh_blank()
    }

    /// Adds a plain text, or finds the one that is there. It is a literal with the datatype `xsd:string`, and what
    /// [`literal`](Document::literal) says about its text holds here too.
    ///
    /// ```
    /// use lekton_rdf::{Document, vocab};
    ///
    /// let mut document = Document::new();
    /// let alice = document.iri("http://example.com/alice")?;
    /// let name = document.string("Alice")?;
    /// document.add(alice, vocab::rdfs::LABEL, name)?;
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The dictionary is full ([`Capacity`](crate::TermErrorKind::Capacity)).
    pub fn string(&mut self, lexical: &str) -> Result<TermId, TermError> {
        self.literal(lexical, xsd::STRING)
    }

    /// Adds a literal with a datatype, or finds the one that is there. [`string`](Document::string) adds a plain text,
    /// [`integer`](Document::integer) and [`double`](Document::double) a number.
    ///
    /// `lexical` is the text without quotes and with nothing escaped. Whether the datatype allows the text is not
    /// checked, because RDF 1.1 Concepts section 3.3 accepts a literal whose text its datatype refuses. The text cannot
    /// borrow from this document, so one that was read from it is copied into a `String` first.
    ///
    /// ```
    /// use lekton_rdf::{Document, vocab};
    ///
    /// let mut document = Document::new();
    /// let height = document.literal("1.75", vocab::xsd::DECIMAL)?;
    /// let birthday = document.literal("1984-05-23", vocab::xsd::DATE)?;
    /// assert_ne!(height, birthday);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// A datatype that is known by its IRI is added first, in a statement of its own. The compiler refuses a call of
    /// [`iri`](Document::iri) among the arguments of `literal`, because both change the document.
    ///
    /// ```
    /// use lekton_rdf::Document;
    ///
    /// let mut document = Document::new();
    /// let metre = document.iri("http://example.com/metre")?;
    /// let length = document.literal("84.5", metre)?;
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// - [`ReservedDatatype`](crate::TermErrorKind::ReservedDatatype): the datatype is `rdf:langString`, which
    ///   only a literal with a language tag has, or `rdf:dirLangString`, which RDF 1.2 reserves.
    /// - [`NotADatatype`](crate::TermErrorKind::NotADatatype): the datatype is not an IRI.
    /// - [`UnknownTerm`](crate::TermErrorKind::UnknownTerm): the datatype is not a term of this document.
    /// - [`Capacity`](crate::TermErrorKind::Capacity): the dictionary is full.
    pub fn literal(&mut self, lexical: &str, datatype: TermId) -> Result<TermId, TermError> {
        self.dictionary.literal(lexical, datatype)
    }

    /// Adds a literal with a language tag, or finds the one that is there. Its datatype is `rdf:langString`, and what
    /// [`literal`](Document::literal) says about its text holds here too.
    ///
    /// The tag is kept in lowercase, so tags that differ only in the case of their letters give the same term, and `de-AT` reads as
    /// `de-at`. Compare it with a [`LanguageTag`], which ignores the case of the letters. A tag that was read from this document is
    /// made again from a copy, because it cannot be borrowed either.
    ///
    /// ```
    /// use lekton_rdf::{Document, LanguageTag};
    ///
    /// let mut document = Document::new();
    /// let greeting = document.lang_literal("hallo", LanguageTag::new("de-AT")?)?;
    /// assert_eq!(greeting.display(&document).to_string(), "\"hallo\"@de-at");
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The dictionary is full ([`Capacity`](crate::TermErrorKind::Capacity)).
    pub fn lang_literal(&mut self, lexical: &str, language: LanguageTag<'_>) -> Result<TermId, TermError> {
        self.dictionary.lang_literal(lexical, language)
    }
}
