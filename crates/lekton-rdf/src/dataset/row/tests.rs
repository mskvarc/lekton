//! Tests of the packing.

use crate::{
    GraphName,
    Quad,
    TermId,
    TermKind,
    dataset::{order::Order, row::Row},
};
use alloc::vec::Vec;

/// Ids at the ends of their kinds.
fn ids() -> Vec<TermId> {
    let every = [0, TermId::INDEX_LIMIT - 1, 1];
    let indexes = every.into_iter().take(if cfg!(miri) { 2 } else { 3 });
    [TermKind::Iri, TermKind::Blank, TermKind::Literal]
        .into_iter()
        .flat_map(|kind| indexes.clone().map(move |index| TermId::new(kind, index).unwrap()))
        .collect()
}

/// Quads with every pair of these ids in neighbouring positions, whether RDF allows them there or not.
fn quads() -> Vec<Quad> {
    let ids = ids();
    let mut quads = Vec::new();
    for &first in &ids {
        for &second in &ids {
            for graph in [GraphName::Default, GraphName::Named(first), GraphName::Named(second)] {
                quads.push(Quad::from_checked(first, second, first, graph));
                quads.push(Quad::from_checked(second, first, second, graph));
            }
        }
    }
    quads
}

#[test]
fn a_row_gives_its_quad_back() {
    let quads = quads();
    for order in Order::ALL {
        for &quad in quads.iter().step_by(if cfg!(miri) { 5 } else { 1 }) {
            assert_eq!(Row::new(order, quad).quad(order), Some(quad));
        }
    }
}

#[test]
fn rows_compare_as_the_arranged_terms_do() {
    let quads = quads();
    for order in Order::ALL {
        let key = |quad: Quad| order.arrange([Some(quad.subject()), Some(quad.predicate()), Some(quad.object()), quad.graph().term()]);
        for &left in quads.iter().step_by(if cfg!(miri) { 23 } else { 1 }) {
            for &right in quads.iter().step_by(if cfg!(miri) { 29 } else { 7 }) {
                assert_eq!(Row::new(order, left).cmp(&Row::new(order, right)), key(left).cmp(&key(right)));
            }
        }
    }
}

#[test]
fn the_last_row_with_the_same_start_fills_the_rest() {
    let row = Row::from_parts([1, 2, 3, 4]);
    let max = u32::MAX;
    let expected = [[max; 4], [1, max, max, max], [1, 2, max, max], [1, 2, 3, max], [1, 2, 3, 4]];
    for (count, parts) in expected.into_iter().enumerate() {
        assert_eq!(row.last_with_same(count), Row::from_parts(parts));
    }
}
