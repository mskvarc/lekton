//! One statement of a text.

pub(crate) mod statements;

use core::ops::Range;
use lekton_rdf::Quad;

/// One statement and its place in the text.
///
/// ```
/// use lekton_rdf::{Dictionary, vocab};
///
/// let text = "<http://example.com/a> <http://www.w3.org/2000/01/rdf-schema#label> \"a\" .";
/// let mut dictionary = Dictionary::new();
/// for statement in lekton_nquads::statements(text, &mut dictionary) {
///     let statement = statement?;
///     if statement.quad().predicate() == vocab::rdfs::LABEL {
///         println!("a label at {:?}", text.get(statement.span()));
///     }
/// }
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Statement {
    /// What the text states.
    quad: Quad,
    /// Where the text states it.
    span: Range<usize>,
}

impl Statement {
    /// A statement at `span`.
    pub(crate) const fn new(quad: Quad, span: Range<usize>) -> Statement {
        Statement { quad, span }
    }

    /// What the text states. A statement of N-Triples is in the default graph, and [`Quad::triple`] gives it as a triple.
    ///
    /// ```
    /// use lekton_rdf::{Dictionary, vocab};
    ///
    /// let text = "<http://example.com/a> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <http://example.com/c> .";
    /// let mut dictionary = Dictionary::new();
    /// for statement in lekton_nquads::statements(text, &mut dictionary) {
    ///     assert_eq!(statement?.quad().predicate(), vocab::rdf::TYPE);
    /// }
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn quad(&self) -> Quad {
        self.quad
    }

    /// The bytes of the text from the first character of the subject to the dot.
    ///
    /// ```
    /// use lekton_rdf::Dictionary;
    ///
    /// let text = "_:a <http://example.com/b> _:c . # a comment";
    /// let mut dictionary = Dictionary::new();
    /// for statement in lekton_nquads::statements(text, &mut dictionary) {
    ///     assert_eq!(
    ///         text.get(statement?.span()),
    ///         Some("_:a <http://example.com/b> _:c .")
    ///     );
    /// }
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn span(&self) -> Range<usize> {
        self.span.start..self.span.end
    }
}
