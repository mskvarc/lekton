//! Tests of reading and jumping.

use crate::{
    GraphName,
    Indexes,
    Quad,
    TermId,
    TermKind,
    dataset::{
        order::Order,
        row::Row,
        rows::Rows,
        stretch::{NEAR_ROWS, Reader, Stretch},
    },
};
use alloc::vec::Vec;

/// The row of a quad that differs from others in its object alone.
fn row(number: u32) -> Row {
    let id = |number| TermId::new(TermKind::Iri, number).unwrap();
    Row::new(Order::Spog, Quad::from_checked(id(1), id(1), id(number), GraphName::Default))
}

#[test]
fn a_reader_stays_between_the_ends_wherever_it_jumps() {
    let quads: Vec<Quad> = (0..60).map(|number| row(number).quad(Order::Spog).unwrap()).collect();
    let mut rows = Rows::default();
    rows.merge(Indexes::SPOG, &quads);
    let stretch = Stretch {
        order: Order::Spog,
        low: row(10),
        high: row(50),
        group_depth: None,
    };
    let near = u32::try_from(NEAR_ROWS).unwrap();
    assert!(Reader::new(&rows, stretch).eq((10..=50).map(row)));
    // Behind a row that is near, at the last one that is stepped to, further away, and at and beyond the end.
    for last in [10, 11, 10 + near, 11 + near, 12 + near, 40, 49, 50, 51, 59] {
        let mut reader = Reader::new(&rows, stretch);
        assert_eq!(reader.next(), Some(row(10)));
        reader.jump_behind(row(last));
        assert!(reader.eq((last + 1..=50).map(row)), "behind {last}");
    }
}
