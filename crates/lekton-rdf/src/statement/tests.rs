//! Tests of the position check, over every position and kind.

use crate::{GraphName, Position, PositionError, Quad, TermId, TermKind, Triple, vocab::rdf};
use alloc::{string::ToString, vec::Vec};

/// One term of each kind.
const TERMS: [TermId; 3] = [
    TermId::new(TermKind::Iri, 7).unwrap(),
    TermId::new(TermKind::Blank, 7).unwrap(),
    TermId::new(TermKind::Literal, 7).unwrap(),
];

/// The table of RDF 1.1 Concepts sections 3.1 and 4.
fn allowed(position: Position, kind: TermKind) -> bool {
    match position {
        Position::Subject | Position::Graph => [TermKind::Iri, TermKind::Blank].contains(&kind),
        Position::Predicate => kind == TermKind::Iri,
        Position::Object => [TermKind::Iri, TermKind::Blank, TermKind::Literal].contains(&kind),
    }
}

/// What the constructors should answer for these terms, with the first position at fault.
fn expected(terms: &[(Position, TermId)]) -> Result<(), PositionError> {
    let refused = terms.iter().find(|(position, term)| !allowed(*position, term.kind()));
    refused.map_or(Ok(()), |(position, term)| Err(PositionError::new(*position, term.kind())))
}

#[test]
fn a_triple_accepts_exactly_the_kinds_that_rdf_allows() {
    for subject in TERMS {
        for predicate in TERMS {
            for object in TERMS {
                let result = Triple::new(subject, predicate, object);
                let checked = expected(&[(Position::Subject, subject), (Position::Predicate, predicate), (Position::Object, object)]);
                assert_eq!(result.map(|_| ()), checked);
                if let Ok(triple) = result {
                    assert_eq!([triple.subject(), triple.predicate(), triple.object()], [subject, predicate, object]);
                }
            }
        }
    }
}

#[test]
fn a_quad_accepts_exactly_the_kinds_that_rdf_allows() {
    let graphs: Vec<GraphName> = TERMS.map(GraphName::Named).into_iter().chain([GraphName::Default]).collect();
    for subject in TERMS {
        for predicate in TERMS {
            for object in TERMS {
                for &graph in &graphs {
                    let mut terms = Vec::from([(Position::Subject, subject), (Position::Predicate, predicate), (Position::Object, object)]);
                    terms.extend(graph.term().map(|name| (Position::Graph, name)));
                    let result = Quad::new(subject, predicate, object, graph);
                    assert_eq!(result.map(|_| ()), expected(&terms));
                    if let Ok(quad) = result {
                        assert_eq!((quad.triple(), quad.graph()), (Triple::new(subject, predicate, object).unwrap(), graph));
                    }
                }
            }
        }
    }
}

#[test]
fn a_triple_enters_a_graph_that_an_iri_or_a_blank_node_names() {
    let triple = Triple::new(rdf::NIL, rdf::TYPE, rdf::LIST).unwrap();
    for name in TERMS {
        let quad = triple.in_graph(name);
        assert_eq!(quad.is_ok(), allowed(Position::Graph, name.kind()));
        // A term and the name of a graph mean the same, whichever way the quad is made.
        assert_eq!(quad, triple.in_graph(GraphName::Named(name)));
        assert_eq!(quad, Quad::new(rdf::NIL, rdf::TYPE, rdf::LIST, name));
    }
    assert_eq!(triple.in_graph(GraphName::Default), Ok(Quad::from(triple)));
    assert_eq!(Quad::new(rdf::NIL, rdf::TYPE, rdf::LIST, GraphName::Default), Ok(Quad::from(triple)));
}

#[test]
fn a_quad_gives_its_terms_in_order_and_no_graph_for_the_default_graph() {
    let [iri, blank, literal] = TERMS;
    let named = Quad::new(blank, iri, literal, GraphName::Named(blank)).unwrap();
    assert_eq!(named.terms().collect::<Vec<_>>(), [blank, iri, literal, blank]);
    let unnamed = Quad::new(blank, iri, literal, GraphName::Default).unwrap();
    assert_eq!(unnamed.terms().collect::<Vec<_>>(), [blank, iri, literal]);
}

#[test]
fn the_terms_of_a_quad_count_those_that_are_left() {
    let [iri, blank, literal] = TERMS;
    for (graph, count) in [(GraphName::Named(blank), 4), (GraphName::Default, 3)] {
        let mut terms = Quad::new(blank, iri, literal, graph).unwrap().terms();
        for left in (0..=count).rev() {
            assert_eq!((terms.len(), terms.size_hint()), (left, (left, Some(left))));
            assert_eq!(terms.next().is_some(), left > 0);
        }
    }
}

#[test]
fn a_statement_can_be_a_constant() {
    const NIL_IS_A_LIST: Result<Triple, PositionError> = Triple::new(rdf::NIL, rdf::TYPE, rdf::LIST);
    assert_eq!(NIL_IS_A_LIST.map(Triple::object), Ok(rdf::LIST));
}

#[test]
fn the_error_of_a_position_says_what_is_allowed_and_what_was_given() {
    let [iri, blank, literal] = TERMS;
    let refused = [
        (
            Quad::new(literal, iri, iri, GraphName::Default),
            "a literal cannot be the subject, which has to be an IRI or a blank node",
        ),
        (
            Quad::new(iri, blank, iri, GraphName::Default),
            "a blank node cannot be the predicate, which has to be an IRI",
        ),
        (
            Quad::new(iri, iri, iri, GraphName::Named(literal)),
            "a literal cannot be the graph name, which has to be an IRI or a blank node",
        ),
    ];
    for (result, message) in refused {
        assert_eq!(result.unwrap_err().to_string(), message);
    }
    let error = Quad::new(blank, literal, blank, GraphName::Default).unwrap_err();
    assert_eq!((error.position(), error.found()), (Position::Predicate, TermKind::Literal));
}
