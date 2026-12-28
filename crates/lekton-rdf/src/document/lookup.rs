//! Finding and reading the terms of a document without changing it.

use crate::{Document, LanguageTag, TermId, TermRef, vocab::xsd};

impl Document {
    /// The id of an IRI that the document has, or `None`. Nothing is added, unlike with [`iri`](Document::iri).
    ///
    /// `None` means that the document does not have the IRI, so no statement uses it.
    ///
    /// ```
    /// use lekton_rdf::{Document, Pattern};
    ///
    /// fn count_about(document: &Document, iri: &str) -> usize {
    ///     document.get_iri(iri).map_or(0, |subject| {
    ///         document.scan(Pattern::ANY.subject(subject)).count()
    ///     })
    /// }
    /// assert_eq!(count_about(&Document::new(), "http://example.com/alice"), 0);
    /// ```
    #[must_use]
    pub fn get_iri(&self, iri: &str) -> Option<TermId> {
        self.dictionary.get_iri(iri)
    }

    /// The blank node that a label names in this document, or `None`. The label has no leading `_:`, and nothing is added.
    ///
    /// ```
    /// use lekton_rdf::Document;
    ///
    /// let mut document = Document::new();
    /// let alice = document.blank("alice")?;
    /// assert_eq!(document.get_blank("alice"), Some(alice));
    /// assert_eq!(document.get_blank("bob"), None);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn get_blank(&self, label: &str) -> Option<TermId> {
        self.blank_scope.get(label)
    }

    /// The id of a plain text that the document has, or `None`. Nothing is added.
    ///
    /// ```
    /// use lekton_rdf::{Document, Pattern};
    ///
    /// fn is_used(document: &Document, text: &str) -> bool {
    ///     document
    ///         .get_string(text)
    ///         .is_some_and(|text| document.scan(Pattern::ANY.object(text)).next().is_some())
    /// }
    /// assert!(!is_used(&Document::new(), "Alice"));
    /// ```
    #[must_use]
    pub fn get_string(&self, lexical: &str) -> Option<TermId> {
        self.get_literal(lexical, xsd::STRING)
    }

    /// The id of a literal that the document has, or `None`. Nothing is added.
    ///
    /// ```
    /// use lekton_rdf::{Document, vocab};
    ///
    /// let mut document = Document::new();
    /// let answer = document.literal("42", vocab::xsd::INTEGER)?;
    /// assert_eq!(
    ///     document.get_literal("42", vocab::xsd::INTEGER),
    ///     Some(answer)
    /// );
    /// assert_eq!(document.get_literal("42", vocab::xsd::STRING), None);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn get_literal(&self, lexical: &str, datatype: TermId) -> Option<TermId> {
        self.dictionary.get_literal(lexical, datatype)
    }

    /// The id of a literal with a language tag that the document has, or `None`. Nothing is added.
    ///
    /// ```
    /// use lekton_rdf::{Document, LanguageTag};
    ///
    /// let mut document = Document::new();
    /// let german = LanguageTag::new("de")?;
    /// let hello = document.lang_literal("hallo", german)?;
    /// assert_eq!(document.get_lang_literal("hallo", german), Some(hello));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn get_lang_literal(&self, lexical: &str, language: LanguageTag<'_>) -> Option<TermId> {
        self.dictionary.get_lang_literal(lexical, language)
    }

    /// The term that an id names, or `None` if the document does not have it. [`TermId::display`] writes a term without looking at it.
    ///
    /// ```
    /// use lekton_rdf::{Document, TermRef};
    ///
    /// let mut document = Document::new();
    /// let name = document.string("Alice")?;
    /// if let Some(TermRef::Literal(literal)) = document.resolve(name) {
    ///     assert_eq!(literal.lexical(), "Alice");
    /// }
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn resolve(&self, id: TermId) -> Option<TermRef<'_>> {
        self.dictionary.resolve(id)
    }
}
