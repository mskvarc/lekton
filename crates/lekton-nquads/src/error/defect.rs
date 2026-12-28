//! What can be wrong with a text.

use crate::{ParseErrorKind, enclosed::Enclosed};
use core::{error::Error, fmt};
use lekton_rdf::{TermError, TermErrorKind};

/// What is wrong at some place of a text.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Defect {
    /// Something else stands where a part of a statement belongs.
    Unexpected {
        /// What belongs there.
        expected: Expected,
        /// What stands there.
        found: Found,
    },
    /// A token has no closing delimiter on its line.
    Unterminated(Enclosed),
    /// The line ends before the dot.
    MissingDot,
    /// A character that an IRI cannot hold.
    IriCharacter(char),
    /// No blank node label follows `_:`.
    NoBlankLabel,
    /// A colon follows a blank node label.
    ColonInBlankLabel,
    /// No language tag follows `@`.
    NoLanguageTag,
    /// A backslash does not begin an escape sequence of the token.
    Escape(Enclosed),
    /// A numeric escape is a surrogate or lies above U+10FFFF.
    NoCharacter,
    /// A statement of N-Triples has a fourth term.
    GraphName,
    /// Syntax that RDF 1.2 added.
    Rdf12(Rdf12Syntax),
    /// The dictionary refuses a term.
    Term(TermError),
}

/// What belongs at a place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Expected {
    /// The subject.
    Subject,
    /// The predicate.
    Predicate,
    /// The object.
    Object,
    /// The graph name, once it is clear that a term follows the object.
    GraphName,
    /// What can follow the object in N-Quads.
    GraphNameOrDot,
    /// The dot.
    Dot,
    /// The end of the line, after the dot.
    LineEnd,
    /// The second `^` before a datatype.
    SecondCaret,
    /// The datatype after `^^`.
    Datatype,
}

/// What stands in the place of something else.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Found {
    /// A character that begins nothing that belongs there.
    Character(char),
    /// The end of the line, or of the text.
    LineEnd,
    /// A whole literal.
    Literal,
    /// A whole blank node.
    BlankNode,
}

/// Syntax of RDF 1.2 that a text of RDF 1.1 cannot have.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Rdf12Syntax {
    /// `<<(`, which begins a triple term.
    TripleTerm,
    /// The base direction of a literal, as in `@en--ltr`.
    BaseDirection,
    /// A `VERSION` line.
    Version,
}

impl Expected {
    /// Whether a blank node can stand there.
    pub(crate) const fn allows_blank_nodes(self) -> bool {
        matches!(self, Expected::Subject | Expected::Object | Expected::GraphName)
    }

    /// Whether a literal can stand there.
    pub(crate) const fn allows_literals(self) -> bool {
        matches!(self, Expected::Object)
    }

    /// What belongs there and what it can be, as the end of a sentence about what was found instead.
    const fn as_str(self) -> &'static str {
        match self {
            Expected::Subject => "the subject belongs, which is an IRI or a blank node",
            Expected::Predicate => "the predicate belongs, which is an IRI",
            Expected::Object => "the object belongs, which is an IRI, a blank node or a literal",
            Expected::GraphName => "the graph name belongs, which is an IRI or a blank node",
            Expected::GraphNameOrDot => "a graph name or the dot of the statement belongs",
            Expected::Dot => "the dot of the statement belongs",
            Expected::LineEnd => "the line has to end, because it holds one statement",
            Expected::SecondCaret => "the second `^` before a datatype belongs",
            Expected::Datatype => "the datatype belongs, which is an IRI",
        }
    }
}

impl Defect {
    /// What lies behind the defect, as far as the message does not already say it.
    pub(crate) fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Defect::Term(error) => error.source(),
            Defect::Unexpected { .. }
            | Defect::Unterminated(_)
            | Defect::MissingDot
            | Defect::IriCharacter(_)
            | Defect::NoBlankLabel
            | Defect::ColonInBlankLabel
            | Defect::NoLanguageTag
            | Defect::Escape(_)
            | Defect::NoCharacter
            | Defect::GraphName
            | Defect::Rdf12(_) => None,
        }
    }

    /// The kind that callers match on.
    pub(crate) const fn kind(&self) -> ParseErrorKind {
        match self {
            Defect::Unexpected { found, .. } => match found {
                Found::Character(_) | Found::LineEnd => ParseErrorKind::UnexpectedToken,
                Found::Literal | Found::BlankNode => ParseErrorKind::InvalidPosition,
            },
            Defect::Unterminated(_) => ParseErrorKind::Unterminated,
            Defect::MissingDot => ParseErrorKind::MissingDot,
            Defect::IriCharacter(_) => ParseErrorKind::InvalidIri,
            Defect::NoBlankLabel | Defect::ColonInBlankLabel => ParseErrorKind::InvalidBlankLabel,
            Defect::NoLanguageTag => ParseErrorKind::InvalidLanguageTag,
            Defect::Escape(_) | Defect::NoCharacter => ParseErrorKind::InvalidEscape,
            Defect::GraphName => ParseErrorKind::GraphName,
            Defect::Rdf12(_) => ParseErrorKind::Rdf12Syntax,
            Defect::Term(error) => kind_of_term(error.kind()),
        }
    }
}

/// The kind for a term that the dictionary refuses for a reason of this kind.
const fn kind_of_term(kind: TermErrorKind) -> ParseErrorKind {
    match kind {
        TermErrorKind::InvalidIri => ParseErrorKind::InvalidIri,
        TermErrorKind::InvalidBlankLabel => ParseErrorKind::InvalidBlankLabel,
        TermErrorKind::InvalidLanguageTag => ParseErrorKind::InvalidLanguageTag,
        TermErrorKind::ReservedDatatype => ParseErrorKind::ReservedDatatype,
        TermErrorKind::NotADatatype | TermErrorKind::InvalidPosition => ParseErrorKind::InvalidPosition,
        TermErrorKind::UnknownTerm => ParseErrorKind::UnknownTerm,
        TermErrorKind::Capacity => ParseErrorKind::Capacity,
        // A kind that a later release of `lekton-rdf` adds.
        _ => ParseErrorKind::InvalidTerm,
    }
}

impl fmt::Display for Found {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Found::Character(character) => write!(f, "{character:?}"),
            Found::LineEnd => f.write_str("the end of the line"),
            Found::Literal => f.write_str("a literal"),
            Found::BlankNode => f.write_str("a blank node"),
        }
    }
}

impl fmt::Display for Defect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Defect::Unexpected { expected, found } => write!(f, "found {found} where {}", expected.as_str()),
            Defect::Unterminated(Enclosed::Iri) => f.write_str("the IRI has no closing `>` on its line"),
            Defect::Unterminated(Enclosed::Literal) => f.write_str("the literal has no closing `\"` on its line"),
            Defect::MissingDot => f.write_str("the line ends without the dot of its statement"),
            Defect::IriCharacter(character) => write!(f, "an IRI cannot hold {character:?} before its closing `>`"),
            Defect::NoBlankLabel => f.write_str("`_:` has to be followed by a label, which begins with a letter, a digit or `_`"),
            Defect::ColonInBlankLabel => f.write_str("the label of a blank node cannot hold a colon"),
            Defect::NoLanguageTag => f.write_str("`@` has to be followed by a language tag, which begins with a letter"),
            Defect::Escape(Enclosed::Iri) => f.write_str("an IRI allows only the escapes `\\uXXXX` and `\\UXXXXXXXX`, where each X is a hexadecimal digit"),
            Defect::Escape(Enclosed::Literal) => f.write_str(
                "a literal allows only the escapes `\\t`, `\\b`, `\\n`, `\\r`, `\\f`, `\\\"`, `\\'`, `\\\\`, `\\uXXXX` and `\\UXXXXXXXX`, where each X is a hexadecimal digit",
            ),
            Defect::NoCharacter => f.write_str("the escape names no character, which has a number up to 10FFFF outside D800 to DFFF"),
            Defect::GraphName => f.write_str("a statement of N-Triples has three terms, and only N-Quads allows a graph name after them"),
            Defect::Rdf12(Rdf12Syntax::TripleTerm) => f.write_str("a triple term needs RDF 1.2, which is not supported"),
            Defect::Rdf12(Rdf12Syntax::BaseDirection) => f.write_str("a base direction after the language tag needs RDF 1.2, which is not supported"),
            Defect::Rdf12(Rdf12Syntax::Version) => f.write_str("a version line needs RDF 1.2, which is not supported"),
            Defect::Term(error) => fmt::Display::fmt(error, f),
        }
    }
}

#[cfg(test)]
mod tests;
