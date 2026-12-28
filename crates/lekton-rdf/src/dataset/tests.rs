//! Tests of a dataset against the plain meaning of its operations.
//!
//! The quads hold terms of every kind in every position. The storage does not care which of them RDF allows, so that only
//! the constructors of statements decide it.

mod cost;
mod model;
mod queries;

use crate::{Dataset, GraphName, GraphSlot, Indexes, Pattern, Quad, Slot, TermId, TermKind, dataset::order::Order};
use alloc::{format, vec, vec::Vec};

/// Terms that occur in the quads, of every kind.
const PRESENT: [TermId; 3] = [
    TermId::new(TermKind::Iri, 300).unwrap(),
    TermId::new(TermKind::Blank, 0).unwrap(),
    TermId::new(TermKind::Literal, TermId::INDEX_LIMIT - 1).unwrap(),
];

/// A term that occurs in no quad.
const ABSENT: TermId = TermId::new(TermKind::Blank, 1).unwrap();

/// Each of the 63 choices of orders.
fn every_indexes() -> Vec<Indexes> {
    let single = [Indexes::SPOG, Indexes::POSG, Indexes::OSPG, Indexes::GSPO, Indexes::GPOS, Indexes::GOSP];
    (1..64_u32)
        .map(|mask| {
            let kept = (0..6).filter(|bit| mask & (1 << bit) != 0).map(|bit| single[bit]);
            kept.reduce(Indexes::union).unwrap()
        })
        .collect()
}

/// The choices of orders that a test goes through, which are all of them or a few under Miri.
fn tested_indexes() -> Vec<Indexes> {
    if cfg!(miri) {
        vec![Indexes::default(), Indexes::MINIMAL, Indexes::OSPG | Indexes::GPOS]
    } else {
        every_indexes()
    }
}

/// The patterns that a test goes through, which are all of them or a few under Miri.
fn tested_patterns() -> Vec<Pattern> {
    // The step shares no factor with the numbers of slots, so every slot stands in every position.
    every_pattern().into_iter().step_by(if cfg!(miri) { 151 } else { 1 }).collect()
}

/// Every quad of the terms that occur.
fn every_quad() -> Vec<Quad> {
    let mut quads = Vec::new();
    for subject in PRESENT {
        for predicate in PRESENT {
            for object in PRESENT {
                for graph in PRESENT.into_iter().map(GraphName::Named).chain([GraphName::Default]) {
                    quads.push(Quad::from_checked(subject, predicate, object, graph));
                }
            }
        }
    }
    quads
}

/// Patterns with every combination of slots, which are any term, a term that occurs, one that does not and two variables.
fn every_pattern() -> Vec<Pattern> {
    let slots = [
        Slot::Any,
        Slot::Is(PRESENT[0]),
        Slot::Is(PRESENT[2]),
        Slot::Is(ABSENT),
        Slot::Var(0),
        Slot::Var(9),
    ];
    let graphs = [
        GraphSlot::Any,
        GraphSlot::Default,
        GraphSlot::AnyNamed,
        GraphSlot::Is(PRESENT[0]),
        GraphSlot::Is(ABSENT),
        GraphSlot::Var(0),
        GraphSlot::Var(9),
    ];
    let mut patterns = Vec::new();
    for subject in slots {
        for predicate in slots {
            for object in slots {
                for graph in graphs {
                    patterns.push(Pattern::ANY.subject(subject).predicate(predicate).object(object).graph(graph));
                }
            }
        }
    }
    patterns
}

#[test]
fn there_are_63_choices_of_orders() {
    let mut choices: Vec<Vec<Order>> = every_indexes()
        .into_iter()
        .map(|indexes| Order::ALL.into_iter().filter(|order| order.is_in(indexes)).collect())
        .collect();
    choices.sort_by_key(|orders: &Vec<Order>| format!("{orders:?}"));
    choices.dedup();
    assert_eq!(choices.len(), 63);
}

#[test]
fn an_order_of_both_choices_stays() {
    assert_eq!(Indexes::ALL | Indexes::GPOS, Indexes::ALL);
    assert_eq!(Indexes::SPOG.union(Indexes::SPOG), Indexes::SPOG);
}

#[test]
fn debug_shows_the_orders_and_the_size() {
    let dataset = Dataset::with_quads(Indexes::SPOG | Indexes::GPOS, &every_quad());
    assert_eq!(format!("{dataset:?}"), "Dataset { indexes: {Spog, Gpos}, quads: 108, .. }");
    assert_eq!(format!("{:?}", dataset.default_graph()), "GraphView { name: Default, triples: 27, .. }");
}
