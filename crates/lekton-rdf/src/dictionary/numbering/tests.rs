//! Tests of the ids that a dictionary gives.

use crate::{TermId, TermKind, dictionary::numbering::Numbering, vocab::rdf};

/// The kinds of terms.
const KINDS: [TermKind; 3] = [TermKind::Iri, TermKind::Blank, TermKind::Literal];

#[test]
fn an_id_gives_back_its_number() {
    for numbering in [0, 1, Numbering::STARTS - 1].map(Numbering::after) {
        for kind in KINDS {
            for number in [0, 1, Numbering::MOST_TERMS - 1] {
                let id = numbering.id(kind, number).unwrap();
                assert_eq!((id.kind(), numbering.number(id)), (kind, Some(number)));
            }
        }
    }
}

#[test]
fn the_ids_of_every_start_are_apart_from_the_built_in_ones() {
    let numbering = Numbering::after(0);
    let first = numbering.id(TermKind::Iri, 0).unwrap();
    assert_eq!(first.index(), TermId::VOCABULARY_LIMIT);
    assert_eq!(numbering.number(rdf::TYPE), None);
    assert_eq!(Numbering::after(Numbering::STARTS), numbering);
}

#[test]
fn an_id_below_the_start_has_no_number() {
    let (low, high) = (Numbering::after(5), Numbering::after(8));
    let id = low.id(TermKind::Blank, 2).unwrap();
    assert_eq!(high.number(id), None);
    assert_eq!(high.number(low.id(TermKind::Blank, 3).unwrap()), Some(0));
}

#[test]
fn a_number_without_an_id_has_none() {
    let last = Numbering::after(Numbering::STARTS - 1);
    assert!(last.id(TermKind::Literal, Numbering::MOST_TERMS).is_some());
    assert_eq!(last.id(TermKind::Literal, Numbering::MOST_TERMS + 1), None);
    assert_eq!(last.id(TermKind::Literal, u32::MAX), None);
}

/// Eight starts of 2^28 are all the same once in 2^196 runs.
#[cfg(feature = "std")]
#[test]
fn dictionaries_have_starts_of_their_own() {
    let first = Numbering::default();
    assert!((0..7).any(|_| Numbering::default() != first));
}
