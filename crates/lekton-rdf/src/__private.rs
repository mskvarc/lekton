//! What the expansion of the macros calls. Nothing here is part of the API.

use crate::{Quad, TermError, TermId, Triple};
use iri_rs::Iri;

/// The IRI itself if it is valid. In a constant, an invalid one is a compile error.
#[must_use]
pub const fn checked_iri(iri: &'static str) -> &'static str {
    match Iri::<&'static str>::parse_const(iri) {
        Ok(_) => iri,
        Err(error) => error.abort(),
    }
}

/// The triple of three terms whose positions the macro has checked by their notation.
///
/// # Errors
///
/// The first of the arguments that is an error.
pub fn triple(subject: Result<TermId, TermError>, predicate: Result<TermId, TermError>, object: Result<TermId, TermError>) -> Result<Triple, TermError> {
    Ok(Triple::new(subject?, predicate?, object?)?)
}

/// The triple in the graph that the macro has checked by its notation, or in the default graph for `None`.
///
/// # Errors
///
/// The first of the arguments that is an error.
pub fn quad(triple: Result<Triple, TermError>, graph: Option<Result<TermId, TermError>>) -> Result<Quad, TermError> {
    let triple = triple?;
    match graph {
        Some(name) => Ok(triple.in_graph(name?)?),
        None => Ok(triple.into()),
    }
}
