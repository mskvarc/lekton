//! Tests of the layout of an id.

use crate::{TermId, TermKind, vocab::rdf};
use alloc::{format, vec::Vec};
use core::{mem::size_of, num::NonZeroU32};

/// Every kind.
const KINDS: [TermKind; 3] = [TermKind::Iri, TermKind::Blank, TermKind::Literal];

/// Indexes at the ends of the range and between.
const INDEXES: [u32; 5] = [0, 1, 255, 1 << 28, TermId::INDEX_LIMIT - 1];

#[test]
fn an_id_keeps_its_kind_and_index() {
    for kind in KINDS {
        for index in INDEXES {
            let id = TermId::new(kind, index).unwrap();
            assert_eq!((id.kind(), id.index()), (kind, index));
        }
    }
}

#[test]
fn the_kind_tests_agree_with_the_kind() {
    for kind in KINDS {
        for index in INDEXES {
            let id = TermId::new(kind, index).unwrap();
            assert_eq!([id.is_iri(), id.is_blank(), id.is_literal()], KINDS.map(|other| other == kind));
        }
    }
}

#[test]
fn no_two_ids_share_their_bits() {
    let mut bits: Vec<NonZeroU32> = KINDS
        .into_iter()
        .flat_map(|kind| INDEXES.map(|index| TermId::new(kind, index).unwrap().0))
        .collect();
    let count = bits.len();
    bits.sort_unstable();
    bits.dedup();
    assert_eq!(bits.len(), count);
}

#[test]
fn the_top_three_bits_hold_the_kind() {
    assert_eq!(TermId::new(TermKind::Iri, 0).unwrap().0.get(), 1 << 29);
    assert_eq!(TermId::new(TermKind::Blank, 5).unwrap().0.get(), (2 << 29) + 5);
    assert_eq!(TermId::new(TermKind::Literal, TermId::INDEX_LIMIT - 1).unwrap().0.get(), u32::MAX >> 1);
}

#[test]
fn an_absent_id_takes_no_extra_space() {
    assert_eq!(size_of::<TermId>(), 4);
    assert_eq!(size_of::<Option<TermId>>(), 4);
}

#[test]
fn debug_shows_the_kind_and_the_index() {
    assert_eq!(format!("{:?}", TermId::new(TermKind::Blank, 3).unwrap()), "Blank(3)");
    assert_eq!(format!("{:?}", rdf::TYPE), "Iri(0)");
}

#[test]
fn an_index_past_the_last_one_has_no_id() {
    for kind in KINDS {
        assert_eq!(TermId::new(kind, TermId::INDEX_LIMIT - 1).map(TermId::kind), Some(kind));
        assert_eq!(TermId::new(kind, TermId::INDEX_LIMIT), None);
        assert_eq!(TermId::new(kind, u32::MAX), None);
    }
}
