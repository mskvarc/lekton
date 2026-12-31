//! The kinds of mistakes.

/// Why the text could not be read.
///
/// The enum is non-exhaustive, because a later release can tell more cases apart. An error that has one of these kinds today can
/// then get a new one.
///
/// ```
/// use lekton_nquads::ParseErrorKind;
///
/// match lekton_nquads::parse(
///     "_:a <http://example.com/b> <<( _:c <http://example.com/d> _:e )>> .",
/// ) {
///     Ok(document) => println!("{} statements", document.len()),
///     Err(error) if error.kind() == ParseErrorKind::Rdf12Syntax => {
///         println!("the text needs RDF 1.2")
///     }
///     Err(error) => return Err(error.into()),
/// }
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[non_exhaustive]
pub enum ParseErrorKind {
    /// Something else stands where a term, the dot or the end of the line belongs.
    UnexpectedToken,
    /// An IRI has no closing `>`, or a literal no closing `"`, on its line.
    Unterminated,
    /// A statement has no dot at its end.
    MissingDot,
    /// The text between `<` and `>` is not an IRI, or it is relative, or it holds a character that has no place there.
    InvalidIri,
    /// The text after `_:` is not a blank node label. A colon is not part of one, as erratum 30 of RDF 1.1 has it.
    InvalidBlankLabel,
    /// The text after `@` is not a well-formed language tag.
    InvalidLanguageTag,
    /// A backslash does not start an escape sequence of the grammar, or the sequence names no character.
    InvalidEscape,
    /// A literal has `rdf:langString` or `rdf:dirLangString` as its written datatype.
    ReservedDatatype,
    /// A term has a kind that its position does not allow, such as a literal as the subject.
    InvalidPosition,
    /// A term is refused for a reason that has no kind here yet, because a later release of `lekton-rdf` added it.
    /// [`ParseError::message`](crate::ParseError::message) says what is wrong.
    InvalidTerm,
    /// A statement has a graph name, and the text is read as [`NTriples`](crate::Syntax::NTriples), which has none.
    GraphName,
    /// The text uses syntax of RDF 1.2, which is not supported.
    Rdf12Syntax,
    /// A label names a node that the dictionary does not have, because the scope given to
    /// [`statements_in`](crate::statements_in) belongs to another dictionary.
    UnknownTerm,
    /// The dictionary has no room for another term. [`Dictionary`](lekton_rdf::Dictionary#capacity) says how much it holds.
    Capacity,
}
