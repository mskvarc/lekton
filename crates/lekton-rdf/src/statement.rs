//! Statements whose terms stand in positions that RDF allows.

pub(crate) mod graph_name;
pub(crate) mod quad;
pub(crate) mod triple;

use crate::{Position, PositionError, TermId, TermKind};

/// Refuses a term of a kind that RDF 1.1 Concepts sections 3.1 and 4 do not allow at `position`.
///
/// The methods of [`Triple`](crate::Triple) that make a statement are the only code that asks. Everything else
/// works with any term in any position.
const fn check_position(position: Position, term: TermId) -> Result<(), PositionError> {
    let kind = term.kind();
    let allowed = match position {
        Position::Subject | Position::Graph => !matches!(kind, TermKind::Literal),
        Position::Predicate => matches!(kind, TermKind::Iri),
        Position::Object => true,
    };
    if allowed { Ok(()) } else { Err(PositionError::new(position, kind)) }
}

#[cfg(test)]
mod tests;
