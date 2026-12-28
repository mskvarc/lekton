//! Terms that stand where RDF does not allow them.

use crate::TermKind;
use core::{error::Error, fmt};

/// A term stands in a position of a statement that RDF 1.1 Concepts does not allow it in (sections 3.1 and 4).
///
/// ```
/// use lekton_rdf::{Document, Position, TermKind, Triple, vocab};
///
/// let mut document = Document::new();
/// let node = document.fresh_blank()?;
/// let refused = Triple::new(vocab::rdf::NIL, node, vocab::rdf::NIL).err();
/// assert_eq!(
///     refused.map(|error| (error.position(), error.found())),
///     Some((Position::Predicate, TermKind::Blank))
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PositionError {
    /// Where the term stands.
    position: Position,
    /// What kind of term it is.
    found: TermKind,
}

impl PositionError {
    /// The error of a term of the kind `found` at `position`.
    pub(crate) const fn new(position: Position, found: TermKind) -> PositionError {
        PositionError { position, found }
    }

    /// The position that the term cannot have.
    ///
    /// ```
    /// use lekton_rdf::{Document, Position, Triple, vocab};
    ///
    /// let mut document = Document::new();
    /// let text = document.string("graph")?;
    /// let refused = Triple::new(vocab::rdf::NIL, vocab::rdf::TYPE, vocab::rdf::LIST)?
    ///     .in_graph(text)
    ///     .err();
    /// assert_eq!(refused.map(|error| error.position()), Some(Position::Graph));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn position(&self) -> Position {
        self.position
    }

    /// The kind of the term that was given.
    ///
    /// ```
    /// use lekton_rdf::{Document, TermKind, Triple, vocab};
    ///
    /// let mut document = Document::new();
    /// let text = document.string("Alice")?;
    /// let refused = Triple::new(text, vocab::rdf::TYPE, vocab::rdf::LIST).err();
    /// assert_eq!(refused.map(|error| error.found()), Some(TermKind::Literal));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn found(&self) -> TermKind {
        self.found
    }
}

impl fmt::Display for PositionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (position, allowed) = match self.position {
            Position::Subject => ("subject", "an IRI or a blank node"),
            Position::Predicate => ("predicate", "an IRI"),
            Position::Object => ("object", "an IRI, a blank node or a literal"),
            Position::Graph => ("graph name", "an IRI or a blank node"),
        };
        write!(f, "{} cannot be the {position}, which has to be {allowed}", self.found.with_article())
    }
}

impl Error for PositionError {}

/// A position of a statement.
///
/// The enum is exhaustive, because a statement of an RDF dataset has these four positions and no others.
///
/// ```
/// use lekton_rdf::Position;
///
/// fn allowed(position: Position) -> &'static str {
///     match position {
///         Position::Subject | Position::Graph => "an IRI or a blank node",
///         Position::Predicate => "an IRI",
///         Position::Object => "any term",
///     }
/// }
/// assert_eq!(allowed(Position::Predicate), "an IRI");
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Position {
    /// The subject, an IRI or a blank node.
    Subject,
    /// The predicate, an IRI.
    Predicate,
    /// The object, any term.
    Object,
    /// The graph name, an IRI or a blank node.
    Graph,
}
