//! Terms that a dictionary or a document refuses.

pub(crate) mod defect;

use crate::{
    PositionError,
    TermId,
    error::term::defect::{Defect, Grammar},
};
use alloc::string::ToString;
use core::{error::Error, fmt};

/// A term could not be added, or a statement could not be added because the document does not have one of its terms.
///
/// A [`PositionError`] converts into one, so a function that adds terms and builds statements returns this error alone.
///
/// ```
/// use lekton_rdf::{Document, TermError, vocab};
///
/// fn add_person(document: &mut Document, name: &str) -> Result<(), TermError> {
///     let person = document.fresh_blank()?;
///     let text = document.string(name)?;
///     document.add(person, vocab::rdfs::LABEL, text)?;
///     Ok(())
/// }
/// ```
///
/// ```
/// use lekton_rdf::{Dictionary, TermErrorKind};
///
/// let refused = Dictionary::new().iri("http://example.com/a b").err();
/// assert_eq!(
///     refused.as_ref().map(|error| error.kind()),
///     Some(TermErrorKind::InvalidIri)
/// );
/// assert_eq!(
///     refused.as_ref().and_then(|error| error.input()),
///     Some("http://example.com/a b")
/// );
/// assert_eq!(refused.as_ref().and_then(|error| error.offset()), Some(20));
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct TermError {
    /// What is wrong, with everything that belongs to it.
    defect: Defect,
}

impl TermError {
    /// The error of a text whose part at `offset` does not fit.
    pub(crate) fn invalid(grammar: Grammar, input: &str, offset: usize) -> TermError {
        TermError {
            defect: Defect::Text {
                grammar,
                input: input.into(),
                offset,
            },
        }
    }

    /// The error of a language tag that is longer than any that is read.
    pub(crate) fn long_language_tag(input: &str) -> TermError {
        TermError {
            defect: Defect::LongLanguageTag(input.into()),
        }
    }

    /// The error of the datatype `rdf:langString` or `rdf:dirLangString`.
    pub(crate) const fn reserved_datatype(datatype: TermId) -> TermError {
        TermError {
            defect: Defect::ReservedDatatype(datatype),
        }
    }

    /// The error of a datatype that is not an IRI.
    pub(crate) const fn not_a_datatype(datatype: TermId) -> TermError {
        TermError {
            defect: Defect::NotADatatype(datatype),
        }
    }

    /// The error of a term that the dictionary does not have.
    pub(crate) const fn unknown(term: TermId) -> TermError {
        TermError { defect: Defect::Unknown(term) }
    }

    /// The error of a full dictionary.
    pub(crate) const fn capacity() -> TermError {
        TermError { defect: Defect::Capacity }
    }

    /// What is wrong.
    ///
    /// ```
    /// use lekton_rdf::{LanguageTag, TermErrorKind};
    ///
    /// let refused = LanguageTag::new("").err();
    /// assert_eq!(
    ///     refused.map(|error| error.kind()),
    ///     Some(TermErrorKind::InvalidLanguageTag)
    /// );
    /// ```
    #[must_use]
    pub const fn kind(&self) -> TermErrorKind {
        match &self.defect {
            Defect::Text { grammar, .. } => match grammar {
                Grammar::Iri | Grammar::IriScheme => TermErrorKind::InvalidIri,
                Grammar::BlankLabel => TermErrorKind::InvalidBlankLabel,
                Grammar::LanguageTag => TermErrorKind::InvalidLanguageTag,
            },
            Defect::LongLanguageTag(_) => TermErrorKind::InvalidLanguageTag,
            Defect::ReservedDatatype(_) => TermErrorKind::ReservedDatatype,
            Defect::NotADatatype(_) => TermErrorKind::NotADatatype,
            Defect::Unknown(_) => TermErrorKind::UnknownTerm,
            Defect::Capacity => TermErrorKind::Capacity,
            Defect::Position(_) => TermErrorKind::InvalidPosition,
        }
    }

    /// The text that was refused, or `None` if the error is not about a text. The message shows only the start of a long one.
    ///
    /// ```
    /// use lekton_rdf::{BlankScope, Dictionary};
    ///
    /// let refused = Dictionary::new()
    ///     .blank(&mut BlankScope::new(), "two words")
    ///     .err();
    /// assert_eq!(
    ///     refused.as_ref().and_then(|error| error.input()),
    ///     Some("two words")
    /// );
    /// ```
    #[must_use]
    pub fn input(&self) -> Option<&str> {
        match &self.defect {
            Defect::Text { input, .. } | Defect::LongLanguageTag(input) => Some(input),
            Defect::ReservedDatatype(_) | Defect::NotADatatype(_) | Defect::Unknown(_) | Defect::Capacity | Defect::Position(_) => None,
        }
    }

    /// The byte offset in the refused text at which the first character or subtag starts that does not fit, or `None` if no
    /// single place is at fault. For a text that ends too early it is the length of the text.
    ///
    /// ```
    /// use lekton_rdf::{BlankScope, Dictionary};
    ///
    /// let refused = Dictionary::new()
    ///     .blank(&mut BlankScope::new(), "two words")
    ///     .err();
    /// assert_eq!(refused.and_then(|error| error.offset()), Some(3));
    /// ```
    #[must_use]
    pub const fn offset(&self) -> Option<usize> {
        match &self.defect {
            Defect::Text { offset, .. } => Some(*offset),
            Defect::LongLanguageTag(_)
            | Defect::ReservedDatatype(_)
            | Defect::NotADatatype(_)
            | Defect::Unknown(_)
            | Defect::Capacity
            | Defect::Position(_) => None,
        }
    }

    /// The id that was refused, or `None` if the error is not about an id.
    ///
    /// It is the id that is not in the dictionary for [`UnknownTerm`](TermErrorKind::UnknownTerm), and the datatype for
    /// [`NotADatatype`](TermErrorKind::NotADatatype) and [`ReservedDatatype`](TermErrorKind::ReservedDatatype). An error of the
    /// kind [`InvalidPosition`](TermErrorKind::InvalidPosition) has a [`position_error`](TermError::position_error) instead.
    ///
    /// ```
    /// use lekton_rdf::{Document, Triple, vocab};
    ///
    /// let mut other = Document::new();
    /// let alice = other.iri("http://example.com/alice")?;
    /// let triple = Triple::new(alice, vocab::rdf::TYPE, vocab::rdf::LIST)?;
    /// let refused = Document::new().insert(triple).err();
    /// assert_eq!(refused.and_then(|error| error.term()), Some(alice));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn term(&self) -> Option<TermId> {
        match &self.defect {
            Defect::Unknown(term) | Defect::NotADatatype(term) | Defect::ReservedDatatype(term) => Some(*term),
            Defect::Text { .. } | Defect::LongLanguageTag(_) | Defect::Capacity | Defect::Position(_) => None,
        }
    }

    /// Which position of a statement a term cannot have and what kind of term it is, or `None` for an error of another kind
    /// than [`InvalidPosition`](TermErrorKind::InvalidPosition).
    ///
    /// ```
    /// use lekton_rdf::{Document, Position, TermError, TermKind, vocab};
    ///
    /// fn add_type(document: &mut Document, name: &str) -> Result<bool, TermError> {
    ///     let subject = document.string(name)?;
    ///     document.add(subject, vocab::rdf::TYPE, vocab::rdf::LIST)
    /// }
    ///
    /// let refused = add_type(&mut Document::new(), "Alice").err();
    /// let wrong = refused.and_then(|error| error.position_error());
    /// assert_eq!(
    ///     wrong.map(|error| (error.position(), error.found())),
    ///     Some((Position::Subject, TermKind::Literal))
    /// );
    /// ```
    #[must_use]
    pub const fn position_error(&self) -> Option<PositionError> {
        match &self.defect {
            Defect::Position(error) => Some(*error),
            Defect::Text { .. }
            | Defect::LongLanguageTag(_)
            | Defect::ReservedDatatype(_)
            | Defect::NotADatatype(_)
            | Defect::Unknown(_)
            | Defect::Capacity => None,
        }
    }
}

// A derive would print a refused text in full.
/// Shows the kind, the id that was refused and the message.
impl fmt::Debug for TermError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TermError")
            .field("kind", &self.kind())
            .field("term", &self.term())
            .field("message", &self.to_string())
            .finish()
    }
}

impl fmt::Display for TermError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.defect, f)
    }
}

impl Error for TermError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &self.defect {
            Defect::Text { .. }
            | Defect::LongLanguageTag(_)
            | Defect::ReservedDatatype(_)
            | Defect::NotADatatype(_)
            | Defect::Unknown(_)
            | Defect::Capacity => None,
            Defect::Position(error) => error.source(),
        }
    }
}

/// An error of the kind [`InvalidPosition`](TermErrorKind::InvalidPosition) with the message of the position error, which
/// [`position_error`](TermError::position_error) gives back.
impl From<PositionError> for TermError {
    fn from(error: PositionError) -> TermError {
        TermError {
            defect: Defect::Position(error),
        }
    }
}

/// Why a term or a statement could not be added.
///
/// The enum is non-exhaustive, because a later release can tell more cases apart. An error that has one of these kinds today can
/// then get a new one.
///
/// ```
/// use lekton_rdf::{Document, TermErrorKind, vocab};
///
/// let refused = Document::new()
///     .literal("hallo", vocab::rdf::LANG_STRING)
///     .err();
/// assert_eq!(
///     refused.map(|error| error.kind()),
///     Some(TermErrorKind::ReservedDatatype)
/// );
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[non_exhaustive]
pub enum TermErrorKind {
    /// The text is not an IRI, or it has no scheme (RFC 3987 section 2.2).
    InvalidIri,
    /// The label does not follow the `BLANK_NODE_LABEL` production of RDF 1.1 N-Triples, without the colon, which erratum 30
    /// of RDF 1.1 takes out.
    InvalidBlankLabel,
    /// The language tag is not well-formed (RFC 5646 section 2.2.9), or it has more than 65,535 bytes.
    InvalidLanguageTag,
    /// The datatype is `rdf:langString` or `rdf:dirLangString`, which a literal cannot be given as its datatype.
    ReservedDatatype,
    /// The datatype is a blank node or a literal, and a datatype is an IRI.
    NotADatatype,
    /// The id is not in the dictionary.
    UnknownTerm,
    /// The dictionary has no room for another term of this kind or for its text. [`Dictionary`](crate::Dictionary#capacity) says
    /// how much it holds.
    Capacity,
    /// A term has a kind that its position in a statement does not allow. [`TermError::position_error`] says which.
    InvalidPosition,
}

#[cfg(test)]
mod tests;
