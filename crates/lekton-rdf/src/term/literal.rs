//! A literal held by a dictionary.

use crate::{LanguageTag, TermId, term::IriStr, vocab::rdf};
use core::hash::{Hash, Hasher};

/// A literal (RDF 1.1 Concepts section 3.3).
///
/// A literal has a lexical form, which is its text, and a datatype. A literal with a language tag has the datatype
/// `rdf:langString`.
///
/// Two literals are equal when their lexical forms, their datatype IRIs and their language tags are, also when they
/// come from two dictionaries. The values are not compared, so `"1"` and `"01"` are two literals although both are the
/// `xsd:integer` one.
///
/// ```
/// use lekton_rdf::{Document, TermRef, vocab};
///
/// let mut document = Document::new();
/// let age = document.literal("42", vocab::xsd::INTEGER)?;
/// if let Some(TermRef::Literal(literal)) = document.resolve(age) {
///     assert_eq!(literal.datatype(), vocab::xsd::INTEGER);
///     let years: u32 = literal.lexical().parse()?;
///     assert_eq!(years, 42);
/// }
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy, Debug)]
pub struct LiteralRef<'a> {
    /// The text.
    lexical: &'a str,
    /// The datatype as an id of the same dictionary.
    datatype: TermId,
    /// The datatype IRI, which decides equality across dictionaries.
    datatype_iri: IriStr<'a>,
    /// The language tag of an `rdf:langString`.
    language: Option<LanguageTag<'a>>,
}

impl<'a> LiteralRef<'a> {
    /// The view of a literal with a datatype, which is given as an id and as text.
    pub(crate) const fn typed(lexical: &'a str, datatype: TermId, datatype_iri: &'a str) -> LiteralRef<'a> {
        LiteralRef {
            lexical,
            datatype,
            datatype_iri: IriStr::new(datatype_iri),
            language: None,
        }
    }

    /// The view of a literal with a language tag, whose datatype is `rdf:langString`.
    pub(crate) const fn tagged(lexical: &'a str, language: &'a str, lang_string: &'a str) -> LiteralRef<'a> {
        LiteralRef {
            lexical,
            datatype: rdf::LANG_STRING,
            datatype_iri: IriStr::new(lang_string),
            language: Some(LanguageTag::stored(language)),
        }
    }

    /// Everything that term equality compares.
    const fn parts(&self) -> (&'a str, IriStr<'a>, Option<LanguageTag<'a>>) {
        (self.lexical, self.datatype_iri, self.language)
    }

    /// The lexical form, unescaped and exactly as it was added.
    ///
    /// ```
    /// use lekton_rdf::{Document, TermRef, vocab};
    ///
    /// let mut document = Document::new();
    /// let price = document.literal("1.50", vocab::xsd::DECIMAL)?;
    /// let literal = document.resolve(price).and_then(TermRef::as_literal);
    /// assert_eq!(literal.map(|literal| literal.lexical()), Some("1.50"));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn lexical(self) -> &'a str {
        self.lexical
    }

    /// The datatype, as an id of the same dictionary. It is [`vocab::rdf::LANG_STRING`](crate::vocab::rdf::LANG_STRING) for a
    /// literal with a language tag. [`datatype_iri`](LiteralRef::datatype_iri) gives its text.
    ///
    /// ```
    /// use lekton_rdf::{Document, TermRef, vocab};
    ///
    /// let mut document = Document::new();
    /// let name = document.string("Alice")?;
    /// let literal = document.resolve(name).and_then(TermRef::as_literal);
    /// assert!(literal.is_some_and(|literal| literal.datatype() == vocab::xsd::STRING));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn datatype(self) -> TermId {
        self.datatype
    }

    /// The IRI of the datatype, which can be read without the dictionary. To ask for a known datatype, compare
    /// [`datatype`](LiteralRef::datatype) with a constant of [`vocab`](crate::vocab).
    ///
    /// ```
    /// use lekton_rdf::{Document, TermRef};
    ///
    /// let mut document = Document::new();
    /// let metre = document.iri("http://example.com/metre")?;
    /// let length = document.literal("84.5", metre)?;
    /// if let Some(TermRef::Literal(literal)) = document.resolve(length) {
    ///     assert_eq!(literal.datatype_iri(), "http://example.com/metre");
    /// }
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn datatype_iri(self) -> IriStr<'a> {
        self.datatype_iri
    }

    /// The language tag, or `None` for a literal without one.
    ///
    /// The tag is in lowercase, also if it was added with capital letters, so `de-AT` reads as `de-at`. Compare it with a
    /// [`LanguageTag`], which ignores the case of the letters.
    ///
    /// ```
    /// use lekton_rdf::{Document, LanguageTag, TermRef};
    ///
    /// let mut document = Document::new();
    /// let hello = document.lang_literal("hallo", LanguageTag::new("de-AT")?)?;
    /// let literal = document.resolve(hello).and_then(TermRef::as_literal);
    /// let tag = literal.and_then(|literal| literal.language());
    /// assert_eq!(tag.map(|tag| tag.as_str()), Some("de-at"));
    /// assert_eq!(tag, Some(LanguageTag::new("de-AT")?));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn language(self) -> Option<LanguageTag<'a>> {
        self.language
    }
}

/// Compares the lexical form, the text of the datatype IRI and the language tag.
impl PartialEq for LiteralRef<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.parts() == other.parts()
    }
}

impl Eq for LiteralRef<'_> {}

/// Written by hand to agree with the equality.
impl Hash for LiteralRef<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.parts().hash(state);
    }
}
