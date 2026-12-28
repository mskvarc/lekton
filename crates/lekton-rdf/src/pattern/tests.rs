//! Tests of what a pattern matches, against its description in words.

use crate::{GraphName, GraphSlot, Pattern, Quad, Slot, TermId, TermKind};
use alloc::vec::Vec;

/// Three different terms.
const TERMS: [TermId; 3] = [
    TermId::new(TermKind::Iri, 1).unwrap(),
    TermId::new(TermKind::Iri, 2).unwrap(),
    TermId::new(TermKind::Blank, 1).unwrap(),
];

/// Every quad of two of the terms.
fn quads() -> Vec<Quad> {
    let [first, second, _] = TERMS;
    let mut quads = Vec::new();
    for bits in 0..24_u8 {
        let term = |bit: u8| if bits & (1 << bit) == 0 { first } else { second };
        let graph = match bits / 8 {
            0 => GraphName::Default,
            1 => GraphName::Named(first),
            _ => GraphName::Named(second),
        };
        quads.push(Quad::from_checked(term(0), term(1), term(2), graph));
    }
    quads
}

#[test]
fn a_fixed_slot_matches_its_term_only() {
    for quad in quads() {
        for term in TERMS {
            assert_eq!(Pattern::ANY.subject(term).matches(quad), quad.subject() == term);
            assert_eq!(Pattern::ANY.predicate(term).matches(quad), quad.predicate() == term);
            assert_eq!(Pattern::ANY.object(term).matches(quad), quad.object() == term);
            assert_eq!(Pattern::ANY.graph(term).matches(quad), quad.graph() == GraphName::Named(term));
        }
        assert!(Pattern::ANY.matches(quad) && Pattern::default().matches(quad));
        assert!(Pattern::ANY.graph(quad.graph()).matches(quad));
        assert_eq!(Pattern::ANY.graph(GraphName::Default), Pattern::ANY.default_graph());
        assert_eq!(Pattern::ANY.default_graph().matches(quad), quad.graph() == GraphName::Default);
        assert_eq!(Pattern::ANY.graph(GraphSlot::AnyNamed).matches(quad), quad.graph() != GraphName::Default);
    }
}

#[test]
fn a_repeated_variable_asks_for_equal_terms() {
    let variable = Slot::Var(7);
    for quad in quads() {
        let (subject, predicate, object, graph) = (quad.subject(), quad.predicate(), quad.object(), quad.graph());
        let expected = [
            (Pattern::ANY.subject(variable), true),
            (Pattern::ANY.subject(variable).predicate(Slot::Var(8)), true),
            (Pattern::ANY.subject(variable).predicate(variable), subject == predicate),
            (Pattern::ANY.subject(variable).object(variable), subject == object),
            (Pattern::ANY.predicate(variable).object(variable), predicate == object),
            (
                Pattern::ANY.subject(variable).predicate(variable).object(variable),
                subject == predicate && predicate == object,
            ),
            // The default graph has no name that could equal a term, but a variable of its own matches it.
            (Pattern::ANY.graph(GraphSlot::Var(7)), true),
            (Pattern::ANY.subject(variable).graph(GraphSlot::Var(7)), graph == GraphName::Named(subject)),
            (Pattern::ANY.predicate(variable).graph(GraphSlot::Var(7)), graph == GraphName::Named(predicate)),
            (Pattern::ANY.object(variable).graph(GraphSlot::Var(7)), graph == GraphName::Named(object)),
            (Pattern::ANY.object(variable).graph(GraphSlot::Var(8)), true),
        ];
        for (pattern, expected) in expected {
            assert_eq!(pattern.matches(quad), expected, "{pattern:?} and {quad:?}");
        }
    }
}

#[test]
fn a_later_setter_replaces_an_earlier_one() {
    let [first, second, _] = TERMS;
    let pattern = Pattern::ANY.subject(first).subject(second).graph(first).default_graph();
    assert_eq!((pattern.subject_slot(), pattern.graph_slot()), (Slot::Is(second), GraphSlot::Default));
    assert_eq!((pattern.predicate_slot(), pattern.object_slot()), (Slot::Any, Slot::Any));
    assert_eq!(pattern.graph(GraphSlot::Any), Pattern::ANY.subject(second));
}

#[test]
fn an_order_of_the_setters_does_not_matter() {
    let [first, second, _] = TERMS;
    assert_eq!(
        Pattern::ANY.subject(first).object(second).graph(second),
        Pattern::ANY.graph(second).object(second).subject(first)
    );
}
