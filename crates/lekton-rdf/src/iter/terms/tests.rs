//! Tests of collecting terms.

use crate::{
    TermId,
    TermKind,
    iter::terms::{Collection, LEAST_COLLECTED},
};
use alloc::vec::Vec;

/// The IRI with this number.
fn id(number: usize) -> TermId {
    TermId::new(TermKind::Iri, u32::try_from(number).unwrap()).unwrap()
}

#[test]
fn the_memory_follows_the_number_of_different_terms() {
    let rounds = if cfg!(miri) { 3 } else { 100 };
    let collect = |different: usize| {
        let mut terms = Collection::new();
        let mut largest = 0;
        for number in 0..rounds * LEAST_COLLECTED {
            terms.extend([id(number % different)]);
            largest = largest.max(terms.terms.capacity());
        }
        (largest, terms.finish())
    };
    let (largest, terms) = collect(3);
    assert!(largest <= 2 * LEAST_COLLECTED, "{largest}");
    assert!(terms.eq([id(0), id(1), id(2)]));
    // A few more than fit before the first removal.
    let different = LEAST_COLLECTED + 7;
    let (largest, terms) = collect(different);
    assert!(largest <= 4 * different, "{largest}");
    // The new vector can take over the memory, so nothing larger may be left.
    let collected: Vec<TermId> = terms.collect();
    assert!(collected.capacity() < 2 * different, "{}", collected.capacity());
    assert!(collected.into_iter().eq((0..different).map(id)));
}
