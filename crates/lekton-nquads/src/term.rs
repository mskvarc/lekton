//! The terms of a statement as the text has them.

use crate::{
    cursor::Cursor,
    enclosed::Enclosed,
    error::{
        Fault,
        defect::{Defect, Expected, Found, Rdf12Syntax},
    },
};
use alloc::borrow::Cow;
use core::ops::Range;
use lekton_rdf::LanguageTag;
use lekton_scan::find_blank_node_label_end;

/// A term that follows the grammar.
pub(crate) enum Term<'a> {
    /// The text between `<` and `>`, which is not known to be an IRI yet.
    Iri(Cow<'a, str>),
    /// The label of a blank node, without `_:`.
    Blank(&'a str),
    /// A literal.
    Literal(Literal<'a>),
}

/// The parts of a literal.
pub(crate) struct Literal<'a> {
    /// The text between the quotes.
    pub(crate) lexical: Cow<'a, str>,
    /// What follows the quotes.
    pub(crate) suffix: Suffix<'a>,
}

/// What follows the closing quote of a literal.
pub(crate) enum Suffix<'a> {
    /// Nothing, so the datatype is `xsd:string` (RDF 1.1 Concepts section 3.3).
    None,
    /// A language tag.
    Language(LanguageTag<'a>),
    /// A datatype.
    Datatype {
        /// The text between `<` and `>`.
        iri: Cow<'a, str>,
        /// The bytes of the datatype, delimiters included.
        span: Range<usize>,
    },
}

/// Reads the term that comes next at the position of `expected`.
pub(crate) fn read_term<'a>(cursor: &mut Cursor<'a>, expected: Expected) -> Result<Term<'a>, Fault> {
    let start = cursor.position();
    match cursor.peek() {
        Some(b'<') if cursor.rest().starts_with("<<(") => {
            cursor.take(3);
            Err(Fault::new(Defect::Rdf12(Rdf12Syntax::TripleTerm), cursor.since(start)))
        }
        Some(b'<') => Enclosed::Iri.read(cursor).map(Term::Iri),
        Some(b'_') if cursor.rest().starts_with("_:") => {
            let label = read_label(cursor)?;
            if expected.allows_blank_nodes() {
                Ok(Term::Blank(label))
            } else {
                let found = Found::BlankNode;
                Err(Fault::new(Defect::Unexpected { expected, found }, cursor.since(start)))
            }
        }
        Some(b'"') => {
            let literal = read_literal(cursor)?;
            if expected.allows_literals() {
                Ok(Term::Literal(literal))
            } else {
                let found = Found::Literal;
                Err(Fault::new(Defect::Unexpected { expected, found }, cursor.since(start)))
            }
        }
        Some(_) | None => Err(unexpected(cursor, expected)),
    }
}

/// The fault of something else than `expected` that comes next. At the end of a line it has no bytes.
pub(crate) fn unexpected(cursor: &Cursor<'_>, expected: Expected) -> Fault {
    let start = cursor.position();
    let (found, length) = match cursor.rest().chars().next() {
        None | Some('\n' | '\r' | '#') => (Found::LineEnd, 0),
        Some(character) => (Found::Character(character), character.len_utf8()),
    };
    Fault::new(Defect::Unexpected { expected, found }, start..start + length)
}

/// Reads a blank node, whose `_:` comes next, and gives its label.
fn read_label<'a>(cursor: &mut Cursor<'a>) -> Result<&'a str, Fault> {
    let start = cursor.position();
    cursor.take(2);
    let label = find_blank_node_label_end(cursor.rest()).and_then(|end| cursor.take(end));
    let label = label.ok_or_else(|| Fault::new(Defect::NoBlankLabel, cursor.since(start)))?;
    let colon = cursor.position();
    if cursor.pass(':') {
        return Err(Fault::new(Defect::ColonInBlankLabel, cursor.since(colon)));
    }
    Ok(label)
}

/// Reads a literal, whose opening quote comes next.
///
/// Its string, its language tag, `^^` and its datatype are terminals of their own, so blanks can stand between them.
fn read_literal<'a>(cursor: &mut Cursor<'a>) -> Result<Literal<'a>, Fault> {
    let lexical = Enclosed::Literal.read(cursor)?;
    let mut ahead = *cursor;
    ahead.skip_blanks();
    let suffix = match ahead.peek() {
        Some(b'@') => Suffix::Language(read_language(&mut ahead)?),
        Some(b'^') => read_datatype(&mut ahead)?,
        // The blanks belong to what comes after the literal.
        Some(_) | None => return Ok(Literal { lexical, suffix: Suffix::None }),
    };
    *cursor = ahead;
    Ok(Literal { lexical, suffix })
}

/// Reads the datatype of a literal, whose first `^` comes next.
fn read_datatype<'a>(cursor: &mut Cursor<'a>) -> Result<Suffix<'a>, Fault> {
    cursor.pass('^');
    if !cursor.pass('^') {
        return Err(unexpected(cursor, Expected::SecondCaret));
    }
    cursor.skip_blanks();
    let start = cursor.position();
    if cursor.peek() != Some(b'<') {
        return Err(unexpected(cursor, Expected::Datatype));
    }
    let iri = Enclosed::Iri.read(cursor)?;
    Ok(Suffix::Datatype {
        iri,
        span: cursor.since(start),
    })
}

/// Reads the language tag of a literal, whose `@` comes next.
///
/// The bytes that `LANGTAG` allows are read as far as they go, and the tag has to be well-formed after BCP 47 as RDF 1.1
/// Concepts section 3.3 demands. That is stricter than the production.
fn read_language<'a>(cursor: &mut Cursor<'a>) -> Result<LanguageTag<'a>, Fault> {
    let start = cursor.position();
    cursor.pass('@');
    let rest = cursor.rest();
    let end = rest.bytes().position(|byte| !byte.is_ascii_alphanumeric() && byte != b'-');
    let text = cursor.take(end.unwrap_or(rest.len())).filter(|text| !text.is_empty());
    let text = text.ok_or_else(|| Fault::new(Defect::NoLanguageTag, cursor.since(start)))?;
    LanguageTag::new(text).map_err(|error| {
        let defect = if has_base_direction(text) {
            Defect::Rdf12(Rdf12Syntax::BaseDirection)
        } else {
            Defect::Term(error)
        };
        Fault::new(defect, cursor.since(start))
    })
}

/// Whether a text that is no language tag has the form of one with a base direction, which RDF 1.2 allows.
fn has_base_direction(text: &str) -> bool {
    let is_direction = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_alphabetic());
    text.split_once("--")
        .is_some_and(|(language, direction)| !language.is_empty() && is_direction(direction))
}

#[cfg(test)]
mod tests;
