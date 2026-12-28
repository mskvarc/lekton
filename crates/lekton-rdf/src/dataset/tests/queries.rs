//! Every pattern on every choice of orders, compared with a filter over all quads.

use crate::{
    Dataset,
    GraphName,
    GraphSlot,
    GraphView,
    Indexes,
    Pattern,
    Position,
    Quad,
    TermId,
    TermKind,
    dataset::tests::{ABSENT, PRESENT, every_quad, tested_indexes, tested_patterns},
};
use alloc::vec::Vec;
use core::fmt::Debug;
use std::collections::BTreeSet;

/// About half of all quads, so that some terms are missing in some positions.
fn some_quads() -> Vec<Quad> {
    let quads = every_quad().into_iter().enumerate();
    quads.filter(|(index, _)| index % 5 < 2 || index % 7 == 0).map(|(_, quad)| quad).collect()
}

/// Checks that an iterator gives these items, each once.
pub(crate) fn assert_same<T: Copy + Ord + Debug>(found: impl Iterator<Item = T>, expected: &BTreeSet<T>, context: &dyn Debug) {
    let found: Vec<T> = found.collect();
    assert_eq!(found.len(), expected.len(), "{context:?}: {found:?}");
    assert_eq!(&found.into_iter().collect::<BTreeSet<T>>(), expected, "{context:?}");
}

#[test]
fn a_scan_gives_the_quads_that_match() {
    let quads = some_quads();
    let patterns = tested_patterns();
    for indexes in tested_indexes() {
        let dataset = Dataset::with_quads(indexes, &quads);
        for &pattern in &patterns {
            let expected = quads.iter().copied().filter(|quad| pattern.matches(*quad)).collect();
            assert_same(dataset.scan(pattern), &expected, &(indexes, pattern));
        }
    }
}

#[test]
fn terms_are_given_once() {
    let quads = some_quads();
    let patterns = tested_patterns();
    for indexes in tested_indexes() {
        let dataset = Dataset::with_quads(indexes, &quads);
        for &pattern in &patterns {
            for position in [Position::Subject, Position::Predicate, Position::Object, Position::Graph] {
                let matching = quads.iter().filter(|quad| pattern.matches(**quad));
                let expected: BTreeSet<TermId> = matching.filter_map(|quad| quad.term(position)).collect();
                assert_same(dataset.terms(position, pattern), &expected, &(indexes, pattern, position));
            }
        }
    }
}

#[test]
fn the_named_queries_ask_for_their_position() {
    let quads = some_quads();
    let dataset: Dataset = quads.iter().copied().collect();
    let pattern = Pattern::ANY.predicate(PRESENT[1]);
    let matching: Vec<Quad> = quads.into_iter().filter(|quad| pattern.matches(*quad)).collect();
    assert_same(dataset.subjects(pattern), &matching.iter().map(|quad| quad.subject()).collect(), &pattern);
    assert_same(dataset.predicates(pattern), &matching.iter().map(|quad| quad.predicate()).collect(), &pattern);
    assert_same(dataset.objects(pattern), &matching.iter().map(|quad| quad.object()).collect(), &pattern);
}

/// The quads of a graph as a filter gives them.
fn in_graph(quads: &[Quad], graph: GraphName) -> impl Iterator<Item = Quad> {
    quads.iter().copied().filter(move |quad| quad.graph() == graph)
}

#[test]
fn a_graph_gives_its_own_quads_that_match() {
    let quads = some_quads();
    let patterns = tested_patterns();
    for indexes in tested_indexes() {
        let dataset = Dataset::with_quads(indexes, &quads);
        assert_eq!(dataset.default_graph().name(), GraphName::Default);
        let names = PRESENT.into_iter().chain([ABSENT]).map(GraphName::Named).chain([GraphName::Default]);
        for name in names {
            let graph = dataset.graph(name);
            assert_eq!(graph.name(), name);
            let all: BTreeSet<Quad> = in_graph(&quads, name).collect();
            assert_same(graph.iter(), &all, &(indexes, name));
            assert_eq!((graph.len(), graph.is_empty()), (all.len(), all.is_empty()));
            for quad in every_quad() {
                let triple = quad.triple();
                assert_eq!(graph.contains(triple), all.contains(&Quad::of_checked(triple, name)));
            }
            for &pattern in &patterns {
                let expected = in_graph(&quads, name).filter(|quad| pattern.matches(*quad)).collect();
                assert_same(graph.scan(pattern), &expected, &(indexes, name, pattern));
            }
        }
    }
}

#[test]
fn the_graphs_are_the_default_one_and_those_with_triples() {
    let quads = some_quads();
    let without_default: Vec<Quad> = quads.iter().copied().filter(|quad| quad.graph() != GraphName::Default).collect();
    let only_default: Vec<Quad> = in_graph(&quads, GraphName::Default).collect();
    for indexes in tested_indexes() {
        for quads in [&quads, &without_default, &only_default, &Vec::new()] {
            let dataset = Dataset::with_quads(indexes, quads);
            let mut names = dataset.graphs().map(GraphView::name);
            assert_eq!(names.next(), Some(GraphName::Default));
            let expected: BTreeSet<GraphName> = quads.iter().filter_map(|quad| quad.graph().term()).map(GraphName::Named).collect();
            assert_same(names, &expected, &indexes);
        }
    }
}

#[test]
fn iterators_stay_at_their_end_and_continue_from_a_clone() {
    let dataset = Dataset::from_iter(some_quads());
    let mut scan = dataset.iter();
    scan.nth(3);
    assert!(scan.clone().eq(scan.by_ref()));
    assert_eq!((scan.next(), scan.next()), (None, None));
    let mut terms = dataset.subjects(Pattern::ANY);
    assert_eq!(terms.by_ref().count(), 3);
    assert_eq!((terms.next(), terms.next()), (None, None));
    let mut graphs = dataset.graphs();
    assert_eq!(graphs.by_ref().count(), 4);
    assert!(graphs.next().is_none() && graphs.next().is_none());
}

#[test]
fn groups_of_any_size_are_passed_whole() {
    let subject = |number: u32| TermId::new(TermKind::Iri, 1_000 + number).unwrap();
    let object = |number: u32| TermId::new(TermKind::Literal, number).unwrap();
    // The subject with number n has n quads, and the last one has many.
    let largest = if cfg!(miri) { 60 } else { 1_000 };
    let sizes = move || (1..40).step_by(if cfg!(miri) { 7 } else { 1 }).chain([largest]).enumerate();
    let quads = sizes().flat_map(|(number, size)| {
        let subject = subject(u32::try_from(number).unwrap());
        (0..size).map(move |other| Quad::from_checked(subject, PRESENT[0], object(other), GraphName::Default))
    });
    let dataset: Dataset = quads.collect();
    let expected = sizes().map(|(number, _)| subject(u32::try_from(number).unwrap())).collect();
    assert_same(dataset.subjects(Pattern::ANY), &expected, &"every subject");
    // Only the larger groups have a quad that matches, and it is the last one of its group for one of them.
    let late = Pattern::ANY.object(object(20));
    let expected = sizes()
        .filter(|(_, size)| *size > 20)
        .map(|(number, _)| subject(u32::try_from(number).unwrap()))
        .collect();
    let by_subject = Dataset::with_quads(Indexes::SPOG, &dataset.iter().collect::<Vec<_>>());
    assert_same(by_subject.subjects(late), &expected, &late);
    assert_same(by_subject.predicates(Pattern::ANY), &BTreeSet::from([PRESENT[0]]), &"every predicate");
}

#[test]
fn passing_a_large_group_at_the_end_of_a_range_stays_in_the_range() {
    let id = |number: u32| TermId::new(TermKind::Iri, 1_000 + number).unwrap();
    // Each of the two subjects has a predicate of its own with 40 objects.
    let quads: Vec<Quad> = (0..40)
        .flat_map(|object| {
            [(1, 10), (2, 11)].map(|(subject, predicate)| Quad::from_checked(id(subject), id(predicate), id(100 + object), GraphName::Named(id(3))))
        })
        .collect();
    let about_first = Pattern::ANY.subject(id(1));
    for indexes in tested_indexes() {
        let dataset = Dataset::with_quads(indexes, &quads);
        for pattern in [about_first, about_first.graph(id(3)), about_first.graph(GraphSlot::AnyNamed)] {
            assert_eq!(dataset.predicates(pattern).collect::<Vec<_>>(), [id(10)], "{indexes:?}");
            assert_eq!(dataset.predicates(pattern.subject(id(2))).collect::<Vec<_>>(), [id(11)], "{indexes:?}");
        }
    }
}

#[test]
fn a_known_number_of_items_is_told() {
    let quads = some_quads();
    let dataset: Dataset = quads.iter().copied().collect();
    let mut every = dataset.iter();
    assert_eq!(every.size_hint(), (quads.len(), Some(quads.len())));
    every.nth(4);
    assert_eq!(every.size_hint(), (quads.len() - 5, Some(quads.len() - 5)));
    assert_eq!((every.by_ref().count(), every.size_hint()), (quads.len() - 5, (0, Some(0))));
    // How many quads a jump passes is not known.
    let mut jumping = dataset.iter();
    let first = jumping.next().unwrap();
    jumping.jump_over(first, 1);
    assert_eq!(jumping.size_hint(), (0, None));
    // A quad has three terms or four.
    for quad in quads {
        let mut terms = quad.terms();
        for left in (0..=quad.terms().count()).rev() {
            assert_eq!(terms.size_hint(), (left, Some(left)));
            terms.next();
        }
    }
    // The predicates of one object are not side by side in any order that is kept, so they are collected.
    let listed = dataset.terms(Position::Predicate, Pattern::ANY.object(PRESENT[0]));
    assert_eq!(listed.size_hint(), (3, Some(3)));
}

#[test]
fn the_size_hint_of_a_graph_is_exact_only_where_nothing_can_match() {
    let dataset = Dataset::with_quads(Indexes::default(), &some_quads());
    for graph in dataset.graphs() {
        let (least, most) = graph.iter().size_hint();
        let count = graph.iter().count();
        assert!(least <= count && most.is_none_or(|most| count <= most), "{graph:?}");
        assert_eq!(graph.scan(Pattern::ANY.graph(ABSENT)).size_hint(), (0, Some(0)), "{graph:?}");
    }
}

#[test]
fn size_hints_are_never_wrong() {
    let quads = some_quads();
    for indexes in tested_indexes() {
        let dataset = Dataset::with_quads(indexes, &quads);
        for pattern in tested_patterns() {
            let (least, most) = dataset.scan(pattern).size_hint();
            let count = dataset.scan(pattern).count();
            assert!(least <= count && most.is_none_or(|most| count <= most), "{indexes:?} {pattern:?}");
            let (least, most) = dataset.subjects(pattern).size_hint();
            let count = dataset.subjects(pattern).count();
            assert!(least <= count && most.is_none_or(|most| count <= most), "{indexes:?} {pattern:?}");
        }
    }
}
