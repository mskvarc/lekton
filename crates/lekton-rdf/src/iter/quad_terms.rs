//! The iterator over the terms of one quad.

use crate::{GraphName, Position, Quad, TermId};
use core::iter::FusedIterator;

/// The terms of one quad. [`Quad::terms`] returns it.
///
/// ```
/// use lekton_rdf::{GraphName, Quad, vocab};
///
/// let quad = Quad::new(
///     vocab::rdfs::LABEL,
///     vocab::rdf::TYPE,
///     vocab::rdf::PROPERTY,
///     GraphName::Default,
/// )?;
/// assert_eq!(quad.terms().filter(|term| term.is_blank()).count(), 0);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Debug)]
pub struct QuadTerms {
    /// The quad to take apart.
    quad: Quad,
    /// The position to give next, or `None` at the end.
    next: Option<Position>,
}

impl QuadTerms {
    /// The terms of `quad` from its subject on.
    pub(crate) const fn new(quad: Quad) -> QuadTerms {
        QuadTerms {
            quad,
            next: Some(Position::Subject),
        }
    }
}

impl Iterator for QuadTerms {
    type Item = TermId;

    fn next(&mut self) -> Option<TermId> {
        let position = self.next?;
        self.next = match position {
            Position::Subject => Some(Position::Predicate),
            Position::Predicate => Some(Position::Object),
            Position::Object => Some(Position::Graph),
            Position::Graph => None,
        };
        self.quad.term(position)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let in_triple = match self.next {
            Some(Position::Subject) => 3,
            Some(Position::Predicate) => 2,
            Some(Position::Object) => 1,
            Some(Position::Graph) | None => 0,
        };
        let in_graph = usize::from(self.next.is_some() && self.quad.graph() != GraphName::Default);
        (in_triple + in_graph, Some(in_triple + in_graph))
    }
}

impl ExactSizeIterator for QuadTerms {}

impl FusedIterator for QuadTerms {}
