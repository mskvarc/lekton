//! The spelling of terms and statements (RDF 1.1 N-Quads, RDF Dataset Canonicalization appendix A).

use crate::{Dictionary, Quad, TermId, TermKind, TermRef, display::escape::write_escaped, term::LiteralRef, vocab::xsd};
use core::fmt;

/// What stands for a term that the dictionary does not have. No parser takes it, because an IRI holds no space.
const UNKNOWN_TERM: &str = "<unknown term>";

/// Writes one term. `write_blank` writes a blank node that the dictionary has, the leading `_:` included.
pub(super) fn write_term<F>(term: TermId, dictionary: &Dictionary, write_blank: &F, f: &mut fmt::Formatter<'_>) -> fmt::Result
where
    F: Fn(TermId, &mut fmt::Formatter<'_>) -> fmt::Result,
{
    match dictionary.resolve(term) {
        Some(TermRef::Iri(iri)) => write_iri(iri.as_str(), f),
        Some(TermRef::Blank(_)) => write_blank(term, f),
        Some(TermRef::Literal(literal)) => write_literal(literal, f),
        None => f.write_str(UNKNOWN_TERM),
    }
}

/// Writes one statement without a line end. One space follows each term, and the default graph has no name to write.
pub(super) fn write_statement<F>(quad: Quad, dictionary: &Dictionary, write_blank: &F, f: &mut fmt::Formatter<'_>) -> fmt::Result
where
    F: Fn(TermId, &mut fmt::Formatter<'_>) -> fmt::Result,
{
    for term in quad.terms() {
        write_term(term, dictionary, write_blank, f)?;
        f.write_str(" ")?;
    }
    f.write_str(".")
}

/// Writes a blank node of `dictionary` with a label that no other node there gets, which is `b` and its number.
fn write_own_label(blank: TermId, dictionary: &Dictionary, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match dictionary.numbering().number(blank) {
        Some(number) => write!(f, "_:b{number}"),
        None => f.write_str(UNKNOWN_TERM),
    }
}

/// Writes the blank nodes of `dictionary` as [`write_given_label`] does.
pub(super) fn given_label<F, L>(dictionary: &Dictionary, label: &F) -> impl Fn(TermId, &mut fmt::Formatter<'_>) -> fmt::Result
where
    F: Fn(TermId) -> Option<L>,
    L: AsRef<str>,
{
    |blank, f| write_given_label(blank, dictionary, label, f)
}

/// Writes a blank node with the label that the caller gives it, or with the one of its dictionary if the caller gives none.
///
/// The label of the caller can be the text that another node gets from the dictionary, such as `b1`. If the caller gives
/// that node no label, `_` is appended to the label. The same is done to a label that is such a text with `_` behind it, so
/// labels that differ stay different.
///
/// It is not inlined, because its code between that of the other terms slows down the writing of those.
#[inline(never)]
fn write_given_label<F, L>(blank: TermId, dictionary: &Dictionary, label: &F, f: &mut fmt::Formatter<'_>) -> fmt::Result
where
    F: Fn(TermId) -> Option<L>,
    L: AsRef<str>,
{
    let Some(given) = label(blank) else {
        return write_own_label(blank, dictionary, f);
    };
    let given = given.as_ref();
    f.write_str("_:")?;
    f.write_str(given)?;
    match labelled_node(given.trim_end_matches('_'), dictionary) {
        Some(other) if dictionary.has(other) && label(other).is_none() => f.write_str("_"),
        Some(_) | None => Ok(()),
    }
}

/// The node of `dictionary` or of a larger one that [`write_own_label`] writes with this label, if there is one.
fn labelled_node(label: &str, dictionary: &Dictionary) -> Option<TermId> {
    let digits = label.strip_prefix('b')?;
    // A number has one spelling here, so `b01` is the label of no node.
    if digits.len() > 1 && !digits.starts_with(|digit| matches!(digit, '1'..='9')) {
        return None;
    }
    dictionary.numbering().id(TermKind::Blank, digits.parse().ok()?)
}

/// Writes an IRI. Nothing in it is escaped, because an IRI holds no character that `IRIREF` does not take as itself.
fn write_iri(iri: &str, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str("<")?;
    f.write_str(iri)?;
    f.write_str(">")
}

/// Writes a literal. A text of the datatype `xsd:string` is written without it, as appendix A asks.
fn write_literal(literal: LiteralRef<'_>, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str("\"")?;
    write_escaped(literal.lexical(), f)?;
    f.write_str("\"")?;
    if let Some(language) = literal.language() {
        f.write_str("@")?;
        f.write_str(language.as_str())
    } else if literal.datatype() == xsd::STRING {
        Ok(())
    } else {
        f.write_str("^^")?;
        write_iri(literal.datatype_iri().as_str(), f)
    }
}
