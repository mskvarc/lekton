//! The syntaxes that the reader knows.

/// One of the two line syntaxes. They share every token, and only N-Quads has a graph name.
///
/// [`Options::syntax`](crate::Options::syntax) takes it. The enum is non-exhaustive, because a later version can read a variant of
/// these two.
///
/// ```
/// use lekton_nquads::{Options, Syntax};
///
/// let text = "<http://example.com/s> <http://example.com/p> _:o <http://example.com/g> .";
/// for (syntax, is_read) in [(Syntax::NQuads, true), (Syntax::NTriples, false)] {
///     assert_eq!(Options::new().syntax(syntax).parse(text).is_ok(), is_read);
/// }
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
#[non_exhaustive]
pub enum Syntax {
    /// RDF 1.1 N-Quads, where a graph name can follow the object.
    #[default]
    NQuads,
    /// RDF 1.1 N-Triples, where the dot follows the object.
    NTriples,
}
