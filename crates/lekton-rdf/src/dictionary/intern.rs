//! Adding terms.

use crate::{
    BlankScope,
    Dictionary,
    LanguageTag,
    TermError,
    TermId,
    TermKind,
    dictionary::{
        built_in,
        limit::Full,
        literals::{LiteralKey, Reading},
        text_set::TextKey,
    },
    error::term::defect::Grammar,
    vocab::rdf,
};
use iri_rs::{Iri, error::Reason};
use lekton_scan::find_blank_node_label_end;

/// The datatype that RDF 1.2 Concepts gives to literals with a base direction.
const DIR_LANG_STRING: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#dirLangString";

impl Dictionary {
    /// Adds an IRI, as [`Document::iri`](crate::Document::iri) describes.
    ///
    /// ```
    /// use lekton_rdf::{Dictionary, TermErrorKind};
    ///
    /// let mut dictionary = Dictionary::new();
    /// let alice = dictionary.iri("http://example.com/alice")?;
    /// assert_eq!(dictionary.iri("http://example.com/alice")?, alice);
    ///
    /// let relative = dictionary.iri("alice").err();
    /// assert_eq!(
    ///     relative.map(|error| error.kind()),
    ///     Some(TermErrorKind::InvalidIri)
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The text is not an IRI, or has no scheme ([`InvalidIri`](crate::TermErrorKind::InvalidIri)), or the
    /// dictionary is full ([`Capacity`](crate::TermErrorKind::Capacity)).
    pub fn iri(&mut self, iri: &str) -> Result<TermId, TermError> {
        if let Some(known) = built_in::find(iri) {
            return Ok(known);
        }
        let key = TextKey::new(&self.hashing, iri);
        if let Some(index) = self.iris.index(key) {
            return self.numbering.id(TermKind::Iri, index).ok_or_else(TermError::capacity);
        }
        if let Err(error) = Iri::<&str>::parse(iri) {
            let no_scheme = matches!(error.reason(), Reason::MissingScheme | Reason::EmptyScheme);
            let grammar = if no_scheme { Grammar::IriScheme } else { Grammar::Iri };
            return Err(TermError::invalid(grammar, iri, error.offset()));
        }
        let index = self.iris.push(&self.hashing, key, self.limit).map_err(Full::error)?;
        self.numbering.id(TermKind::Iri, index).ok_or_else(TermError::capacity)
    }

    /// The blank node that `label` names in `scope`, which is added at the first use of the label.
    ///
    /// [`Document::blank`](crate::Document::blank) says what a label may hold, and does the same with the scope of its
    /// document. A scope belongs to one dictionary. Another one refuses it, because it does not have the nodes. [`TermId`]
    /// describes the rare exceptions.
    ///
    /// ```
    /// use lekton_rdf::{BlankScope, Dictionary};
    ///
    /// let mut dictionary = Dictionary::new();
    /// let mut first_file = BlankScope::new();
    /// let mut second_file = BlankScope::new();
    ///
    /// let node = dictionary.blank(&mut first_file, "b0")?;
    /// assert_eq!(dictionary.blank(&mut first_file, "b0")?, node);
    /// assert_ne!(dictionary.blank(&mut second_file, "b0")?, node);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// - [`InvalidBlankLabel`](crate::TermErrorKind::InvalidBlankLabel): the label breaks the grammar.
    /// - [`UnknownTerm`](crate::TermErrorKind::UnknownTerm): `scope` has a node that is not in this dictionary.
    /// - [`Capacity`](crate::TermErrorKind::Capacity): the dictionary is full.
    pub fn blank(&mut self, scope: &mut BlankScope, label: &str) -> Result<TermId, TermError> {
        self.check_scope(scope)?;
        let key = scope.key(label);
        if let Some(known) = scope.find(key) {
            return Ok(known);
        }
        let end = find_blank_node_label_end(label).unwrap_or(0);
        if end == 0 || end < label.len() {
            return Err(TermError::invalid(Grammar::BlankLabel, label, end));
        }
        let node = self.next_blank().map_err(Full::error)?;
        scope.add(node, key, self.limit).map_err(Full::error)?;
        self.blanks += 1;
        Ok(node)
    }

    /// Adds a blank node without a label, which no other call returns.
    ///
    /// ```
    /// use lekton_rdf::Dictionary;
    ///
    /// let mut dictionary = Dictionary::new();
    /// assert_ne!(dictionary.fresh_blank()?, dictionary.fresh_blank()?);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The dictionary is full ([`Capacity`](crate::TermErrorKind::Capacity)).
    pub fn fresh_blank(&mut self) -> Result<TermId, TermError> {
        let node = self.next_blank().map_err(Full::error)?;
        self.blanks += 1;
        Ok(node)
    }

    /// Adds a literal with a datatype, as [`Document::literal`](crate::Document::literal) describes.
    ///
    /// ```
    /// use lekton_rdf::{Dictionary, vocab};
    ///
    /// let mut dictionary = Dictionary::new();
    /// let one = dictionary.literal("1", vocab::xsd::INTEGER)?;
    /// let padded = dictionary.literal("01", vocab::xsd::INTEGER)?;
    /// assert_ne!(one, padded);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The datatype is not one that a typed literal can have, or the dictionary is full. [`Document::literal`](crate::Document::literal)
    /// lists the kinds.
    pub fn literal(&mut self, lexical: &str, datatype: TermId) -> Result<TermId, TermError> {
        let reading = Reading::of_datatype(datatype).ok_or_else(|| TermError::not_a_datatype(datatype))?;
        let key = LiteralKey::new(&self.hashing, lexical, reading).ok_or_else(TermError::capacity)?;
        let index = if let Some(known) = self.literals.index(key) {
            known
        } else {
            self.check_datatype(datatype)?;
            self.literals.push(&self.hashing, key, self.limit).map_err(Full::error)?
        };
        self.numbering.id(TermKind::Literal, index).ok_or_else(TermError::capacity)
    }

    /// Adds a literal with a language tag, as [`Document::lang_literal`](crate::Document::lang_literal) describes.
    ///
    /// ```
    /// use lekton_rdf::{Dictionary, LanguageTag};
    ///
    /// let mut dictionary = Dictionary::new();
    /// let colour = dictionary.lang_literal("colour", LanguageTag::new("en-GB")?)?;
    /// assert_eq!(
    ///     dictionary.lang_literal("colour", LanguageTag::new("en-gb")?)?,
    ///     colour
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The dictionary is full ([`Capacity`](crate::TermErrorKind::Capacity)).
    pub fn lang_literal(&mut self, lexical: &str, language: LanguageTag<'_>) -> Result<TermId, TermError> {
        let language = self
            .languages
            .intern(&self.hashing, &language.to_lowercase(), self.limit)
            .map_err(Full::error)?;
        let index = self
            .literals
            .intern(&self.hashing, lexical, Reading::Language(language), self.limit)
            .map_err(Full::error)?;
        self.numbering.id(TermKind::Literal, index).ok_or_else(TermError::capacity)
    }

    /// The blank node that is added next.
    fn next_blank(&self) -> Result<TermId, Full> {
        let index = self.limit.next_index(self.blanks as usize)?;
        self.numbering.id(TermKind::Blank, index).ok_or(Full)
    }

    /// Refuses a scope with a node that this dictionary does not have.
    ///
    /// The nodes of a scope are in the order of their ids and those of a dictionary have no gap, so the first one and the last
    /// one decide.
    pub(super) fn check_scope(&self, scope: &BlankScope) -> Result<(), TermError> {
        match scope.outer_nodes().into_iter().flatten().find(|node| !self.has_blank(*node)) {
            Some(node) => Err(TermError::unknown(node)),
            None => Ok(()),
        }
    }

    /// Refuses an IRI that cannot be the datatype of a literal without a language tag.
    fn check_datatype(&self, datatype: TermId) -> Result<(), TermError> {
        match self.iri_text(datatype) {
            None => Err(TermError::unknown(datatype)),
            Some(DIR_LANG_STRING) => Err(TermError::reserved_datatype(datatype)),
            Some(_) if datatype == rdf::LANG_STRING => Err(TermError::reserved_datatype(datatype)),
            Some(_) => Ok(()),
        }
    }
}
