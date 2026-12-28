//! The IRIs that every dictionary knows.

use crate::{
    TermId,
    vocab::table::{IRIS, MULTIPLIERS, SLOTS},
};

/// The text of the built-in IRI at `index`.
pub(crate) fn text(index: u32) -> Option<&'static str> {
    IRIS.get(index as usize).copied()
}

/// The id of an IRI if it is built in.
///
/// The generator of the table chose [`MULTIPLIERS`] so that no two built-in IRIs share a slot, so one comparison decides.
pub(crate) fn find(iri: &str) -> Option<TermId> {
    let [first, second] = MULTIPLIERS;
    let end = iri.as_bytes().last_chunk::<32>()?;
    let front = u128::from_le_bytes(*end.first_chunk()?).wrapping_mul(first);
    let back = u128::from_le_bytes(*end.last_chunk()?).wrapping_mul(second);
    let slot = usize::try_from(front.wrapping_add(back) >> (u128::BITS - SLOTS.len().ilog2())).ok()?;
    let index = *SLOTS.get(slot)?;
    let known = IRIS.get(usize::from(index))?;
    (*known == iri).then(|| TermId::vocabulary(index))
}
