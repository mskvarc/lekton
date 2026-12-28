//! Finding the id of a term without adding it, and the term of an id.

use crate::{
    Dictionary,
    LanguageTag,
    TermId,
    TermKind,
    TermRef,
    dictionary::{
        built_in,
        literals::{LiteralKey, Reading},
        text_set::TextKey,
    },
    term::{BlankRef, IriStr, LiteralRef},
    vocab::rdf,
};

impl Dictionary {
    /// The id of an IRI that is already here, or `None`. Nothing is added.
    ///
    /// ```
    /// use lekton_rdf::{Dictionary, vocab};
    ///
    /// let dictionary = Dictionary::new();
    /// assert_eq!(
    ///     dictionary.get_iri("http://www.w3.org/1999/02/22-rdf-syntax-ns#type"),
    ///     Some(vocab::rdf::TYPE)
    /// );
    /// assert_eq!(dictionary.get_iri("http://example.com/alice"), None);
    /// ```
    #[must_use]
    pub fn get_iri(&self, iri: &str) -> Option<TermId> {
        built_in::find(iri).or_else(|| {
            let index = self.iris.index(TextKey::new(&self.hashing, iri))?;
            self.numbering.id(TermKind::Iri, index)
        })
    }

    /// The id of a literal that is already here, or `None`. Nothing is added.
    ///
    /// ```
    /// use lekton_rdf::{Document, vocab};
    ///
    /// let mut document = Document::new();
    /// let answer = document.literal("42", vocab::xsd::INTEGER)?;
    /// assert_eq!(
    ///     document.dictionary().get_literal("42", vocab::xsd::INTEGER),
    ///     Some(answer)
    /// );
    /// assert_eq!(
    ///     document.dictionary().get_literal("42", vocab::xsd::STRING),
    ///     None
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn get_literal(&self, lexical: &str, datatype: TermId) -> Option<TermId> {
        let index = self.literals.index(LiteralKey::new(&self.hashing, lexical, Reading::of_datatype(datatype)?)?)?;
        self.numbering.id(TermKind::Literal, index)
    }

    /// The id of a literal with a language tag that is already here, or `None`. Nothing is added.
    ///
    /// ```
    /// use lekton_rdf::{Document, LanguageTag};
    ///
    /// let mut document = Document::new();
    /// let german = LanguageTag::new("de")?;
    /// let hello = document.lang_literal("hallo", german)?;
    /// assert_eq!(
    ///     document.dictionary().get_lang_literal("hallo", german),
    ///     Some(hello)
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn get_lang_literal(&self, lexical: &str, language: LanguageTag<'_>) -> Option<TermId> {
        let language = self.languages.index(TextKey::new(&self.hashing, &language.to_lowercase()))?;
        let index = self.literals.index(LiteralKey::new(&self.hashing, lexical, Reading::Language(language))?)?;
        self.numbering.id(TermKind::Literal, index)
    }

    /// The term that an id names, or `None` if the id lies outside this dictionary.
    ///
    /// An id of another dictionary gives `None` too, with the rare exceptions that [`TermId`] describes.
    ///
    /// ```
    /// use lekton_rdf::{Dictionary, TermRef, vocab};
    ///
    /// let mut dictionary = Dictionary::new();
    /// let name = dictionary.literal("Alice", vocab::xsd::STRING)?;
    /// if let Some(TermRef::Literal(literal)) = dictionary.resolve(name) {
    ///     assert_eq!(literal.lexical(), "Alice");
    /// }
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn resolve(&self, id: TermId) -> Option<TermRef<'_>> {
        match id.kind() {
            TermKind::Iri => self.iri_text(id).map(|text| TermRef::Iri(IriStr::new(text))),
            TermKind::Blank => self.has_blank(id).then(|| TermRef::Blank(BlankRef::new(id, self))),
            TermKind::Literal => self.literal_parts(id).map(TermRef::Literal),
        }
    }

    /// The text of an IRI.
    pub(super) fn iri_text(&self, id: TermId) -> Option<&str> {
        match self.numbering.number(id) {
            Some(added) => self.iris.text(added),
            None => built_in::text(id.index()),
        }
    }

    /// Whether a blank node is one of this dictionary.
    pub(super) fn has_blank(&self, id: TermId) -> bool {
        self.numbering.number(id).is_some_and(|number| number < self.blanks)
    }

    /// The view of a literal.
    fn literal_parts(&self, id: TermId) -> Option<LiteralRef<'_>> {
        let (lexical, reading) = self.literals.literal(self.numbering.number(id)?)?;
        match reading {
            Reading::Datatype(datatype) => Some(LiteralRef::typed(lexical, datatype, self.iri_text(datatype)?)),
            Reading::Language(index) => Some(LiteralRef::tagged(lexical, self.languages.text(index)?, self.iri_text(rdf::LANG_STRING)?)),
        }
    }
}
