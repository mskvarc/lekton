//! A term as a caller reads it.

use crate::{
    TermKind,
    term::{BlankRef, IriStr, LiteralRef},
};

/// What a [`TermId`](crate::TermId) names, borrowed from its dictionary (RDF 1.1 Concepts section 3).
///
/// Two values are equal when RDF 1.1 Concepts calls the terms equal, also when they come from two dictionaries. A blank
/// node is equal only to itself, so blank nodes of two dictionaries are never equal.
///
/// A value has no `Display`. [`TermId::display`](crate::TermId::display) writes a term as N-Quads has it, and the
/// views give the bare text.
///
/// The enum is non-exhaustive, because a later version of RDF can add a kind of term. A `match` therefore ends with a
/// wildcard arm, which can also take the `None` of [`Dictionary::resolve`](crate::Dictionary::resolve).
///
/// ```
/// use lekton_rdf::{Dictionary, TermRef, vocab};
///
/// let dictionary = Dictionary::new();
/// match dictionary.resolve(vocab::rdf::TYPE) {
///     Some(TermRef::Iri(iri)) => println!("the IRI {iri}"),
///     Some(TermRef::Blank(_)) => println!("a blank node"),
///     Some(TermRef::Literal(literal)) => println!("the text {:?}", literal.lexical()),
///     _ => println!("not a term of this dictionary"),
/// }
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[non_exhaustive]
pub enum TermRef<'a> {
    /// An IRI (section 3.2).
    Iri(IriStr<'a>),
    /// A blank node (section 3.4).
    Blank(BlankRef<'a>),
    /// A literal (section 3.3).
    Literal(LiteralRef<'a>),
}

impl<'a> TermRef<'a> {
    /// The kind of the term, as [`TermId::kind`](crate::TermId::kind) gives it.
    ///
    /// ```
    /// use lekton_rdf::{Dictionary, TermKind, TermRef, vocab};
    ///
    /// let dictionary = Dictionary::new();
    /// assert_eq!(
    ///     dictionary.resolve(vocab::rdf::TYPE).map(TermRef::kind),
    ///     Some(TermKind::Iri)
    /// );
    /// ```
    #[must_use]
    pub const fn kind(self) -> TermKind {
        match self {
            TermRef::Iri(_) => TermKind::Iri,
            TermRef::Blank(_) => TermKind::Blank,
            TermRef::Literal(_) => TermKind::Literal,
        }
    }

    /// The IRI, or `None` for another kind of term.
    ///
    /// ```
    /// use lekton_rdf::{Dictionary, TermRef, vocab};
    ///
    /// let dictionary = Dictionary::new();
    /// let label = dictionary
    ///     .resolve(vocab::rdfs::LABEL)
    ///     .and_then(TermRef::as_iri);
    /// assert!(label.is_some_and(|iri| iri == "http://www.w3.org/2000/01/rdf-schema#label"));
    /// ```
    #[must_use]
    pub const fn as_iri(self) -> Option<IriStr<'a>> {
        match self {
            TermRef::Iri(iri) => Some(iri),
            TermRef::Blank(_) | TermRef::Literal(_) => None,
        }
    }

    /// The blank node, or `None` for another kind of term.
    ///
    /// ```
    /// use lekton_rdf::{Document, TermRef};
    ///
    /// let mut document = Document::new();
    /// let node = document.fresh_blank()?;
    /// let term = document.resolve(node).and_then(TermRef::as_blank);
    /// assert!(term.is_some_and(|blank| blank.id() == node));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn as_blank(self) -> Option<BlankRef<'a>> {
        match self {
            TermRef::Blank(blank) => Some(blank),
            TermRef::Iri(_) | TermRef::Literal(_) => None,
        }
    }

    /// The literal, or `None` for another kind of term.
    ///
    /// ```
    /// use lekton_rdf::{Document, TermRef, vocab};
    ///
    /// let mut document = Document::new();
    /// let answer = document.literal("42", vocab::xsd::INTEGER)?;
    /// let literal = document.resolve(answer).and_then(TermRef::as_literal);
    /// assert!(literal.is_some_and(|literal| literal.lexical() == "42"));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn as_literal(self) -> Option<LiteralRef<'a>> {
        match self {
            TermRef::Literal(literal) => Some(literal),
            TermRef::Iri(_) | TermRef::Blank(_) => None,
        }
    }
}
