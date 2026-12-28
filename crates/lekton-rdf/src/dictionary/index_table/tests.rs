//! The room that the table has.

use crate::dictionary::{growth::FIRST_TERMS, index_table::IndexTable};

/// The table of the indexes below `count`, each with itself as its hash.
fn table(count: u32) -> IndexTable {
    let mut table = IndexTable::default();
    for index in 0..count {
        table.insert(index.into(), index, u64::from);
    }
    table
}

#[test]
fn the_first_index_makes_room_for_a_small_document() {
    let first = table(1).indexes.capacity();
    assert!(first >= FIRST_TERMS);
    let small = u32::try_from(FIRST_TERMS).unwrap();
    assert_eq!(table(small).indexes.capacity(), first);
}

#[test]
fn no_room_is_left_and_every_index_is_found() {
    for count in [0, 1, if cfg!(miri) { 50 } else { 1_000 }] {
        let mut table = table(count);
        table.shrink_to_fit(u64::from);
        assert_eq!(table.free_room(), 0, "{count}");
        for index in 0..count {
            assert_eq!(table.find(index.into(), |other| other == index), Some(index));
        }
        assert_eq!(table.find(count.into(), |other| other == count), None);
    }
}
