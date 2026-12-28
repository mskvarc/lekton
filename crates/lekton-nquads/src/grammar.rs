//! The statements of N-Triples and N-Quads (RDF 1.1 N-Quads section 4).

use crate::{
    Statement,
    Syntax,
    cursor::Cursor,
    error::{
        Fault,
        defect::{Defect, Expected, Rdf12Syntax},
    },
    labels::Labels,
    repetition::LastTerms,
    term::{Literal, Suffix, Term, read_term, unexpected},
};
use core::ops::Range;
use lekton_rdf::{Dictionary, GraphName, Quad, TermError, TermId, vocab};

/// Reads the statement that begins at the cursor, up to its dot, and adds its terms.
///
/// The dot and the end of the line belong to the statement, so a text that goes on after the dot is at fault. `last` has terms
/// of statements that were read with the same dictionary and labels.
pub(crate) fn read_statement<'a>(
    cursor: &mut Cursor<'a>,
    syntax: Syntax,
    dictionary: &mut Dictionary,
    labels: &mut Labels<'_>,
    last: &mut LastTerms<'a>,
) -> Result<Statement, Fault> {
    let start = cursor.position();
    refuse_version(cursor)?;
    let mut read = |cursor: &mut Cursor<'a>, expected| read_and_add(cursor, expected, dictionary, labels);
    let subject = last.subject.or_read(cursor, |cursor| read(cursor, Expected::Subject))?;
    let predicate = last.predicate.or_read(cursor, |cursor| read(cursor, Expected::Predicate))?;
    let object = read(cursor, Expected::Object)?;
    let (graph, expected) = match (cursor.peek(), syntax) {
        (Some(b'<' | b'_' | b'"'), Syntax::NQuads) => {
            let graph = last.graph.or_read(cursor, |cursor| read(cursor, Expected::GraphName))?;
            (GraphName::Named(graph), Expected::Dot)
        }
        (Some(b'<' | b'_' | b'"'), Syntax::NTriples) => return Err(refuse_fourth_term(cursor)),
        (Some(_) | None, Syntax::NQuads) => (GraphName::Default, Expected::GraphNameOrDot),
        (Some(_) | None, Syntax::NTriples) => (GraphName::Default, Expected::Dot),
    };
    read_dot(cursor, expected)?;
    let span = cursor.since(start);
    read_line_end(cursor)?;
    // The positions were checked by the grammar, so this never fails.
    match Quad::new(subject, predicate, object, graph) {
        Ok(quad) => Ok(Statement::new(quad, span)),
        Err(error) => Err(Fault::new(Defect::Term(TermError::from(error)), span)),
    }
}

/// Reports the `VERSION` line of N-Quads 1.2, which cannot begin a statement of N-Quads 1.1.
fn refuse_version(cursor: &mut Cursor<'_>) -> Result<(), Fault> {
    let is_version = |rest: &str| rest.strip_prefix("VERSION").is_some_and(|rest| rest.starts_with([' ', '\t', '"', '\'']));
    if is_version(cursor.rest()) {
        let start = cursor.position();
        cursor.take("VERSION".len());
        return Err(Fault::new(Defect::Rdf12(Rdf12Syntax::Version), cursor.since(start)));
    }
    Ok(())
}

/// The fault of a fourth term in a statement of N-Triples, whichever kind it has, or of a mistake in that term.
fn refuse_fourth_term(cursor: &mut Cursor<'_>) -> Fault {
    if cursor.rest().starts_with('_') && !cursor.rest().starts_with("_:") {
        // It begins no term, so the only thing that is missing is the dot.
        return unexpected(cursor, Expected::Dot);
    }
    let start = cursor.position();
    // The position of the object allows every kind of term.
    match read_term(cursor, Expected::Object) {
        Ok(_) => Fault::new(Defect::GraphName, cursor.since(start)),
        Err(fault) => fault,
    }
}

/// Reads the dot at the end of a statement. `expected` is what can stand in its place.
fn read_dot(cursor: &mut Cursor<'_>, expected: Expected) -> Result<(), Fault> {
    if cursor.pass('.') {
        return Ok(());
    }
    let fault = unexpected(cursor, expected);
    Err(if fault.span.is_empty() {
        Fault::new(Defect::MissingDot, fault.span)
    } else {
        fault
    })
}

/// Makes sure that nothing but a comment follows the dot on its line.
fn read_line_end(cursor: &mut Cursor<'_>) -> Result<(), Fault> {
    cursor.skip_blanks();
    match cursor.peek() {
        None | Some(b'\n' | b'\r' | b'#') => Ok(()),
        Some(_) => Err(unexpected(cursor, Expected::LineEnd)),
    }
}

/// Reads the term that comes next and the blanks after it, and adds the term to the dictionary.
fn read_and_add(cursor: &mut Cursor<'_>, expected: Expected, dictionary: &mut Dictionary, labels: &mut Labels<'_>) -> Result<TermId, Fault> {
    #[cfg(test)]
    tests::READS.set(tests::READS.get() + 1);
    let start = cursor.position();
    let term = read_term(cursor, expected)?;
    let span = cursor.since(start);
    cursor.skip_blanks();
    let added = match term {
        Term::Iri(text) => dictionary.iri(&text),
        Term::Blank(label) => dictionary.blank(labels.scope_mut(), label),
        Term::Literal(literal) => return add_literal(&literal, span, dictionary),
    };
    added.map_err(|error| Fault::new(Defect::Term(error), span))
}

/// Adds the literal at `span` to the dictionary.
fn add_literal(literal: &Literal<'_>, span: Range<usize>, dictionary: &mut Dictionary) -> Result<TermId, Fault> {
    let lexical = &literal.lexical;
    let (added, span) = match &literal.suffix {
        Suffix::None => (dictionary.literal(lexical, vocab::xsd::STRING), span),
        Suffix::Language(language) => (dictionary.lang_literal(lexical, *language), span),
        Suffix::Datatype { iri, span: datatype_span } => {
            let datatype = dictionary.iri(iri);
            (datatype.and_then(|datatype| dictionary.literal(lexical, datatype)), datatype_span.clone())
        }
    };
    added.map_err(|error| Fault::new(Defect::Term(error), span))
}

#[cfg(test)]
mod tests;
