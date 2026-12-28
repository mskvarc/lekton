//! Random series of changes, compared with a plain set of quads.

use crate::{
    Dataset,
    Dictionary,
    GraphName,
    Indexes,
    Pattern,
    Quad,
    TermErrorKind,
    TermId,
    TermKind,
    Triple,
    dataset::{
        order::Order,
        row::Row,
        tests::{every_pattern, every_quad, queries::assert_same, tested_indexes},
    },
    vocab::{rdf, xsd},
};
use alloc::vec::Vec;
use proptest::{collection::vec, prelude::*, sample::select};
use std::collections::BTreeSet;

/// One change.
#[derive(Clone, Debug)]
enum Change {
    /// Adds one quad.
    Insert(Quad),
    /// Adds several at once.
    Extend(Vec<Quad>),
    /// Removes one quad.
    Remove(Quad),
    /// Removes what matches.
    RemoveMatching(Pattern),
    /// Gives back the free room, which changes no quad.
    Shrink,
}

/// Changes over a small set of quads, so that many meet a quad that is there.
fn change() -> impl Strategy<Value = Change> {
    let quad = || select(every_quad());
    prop_oneof![
        4 => quad().prop_map(Change::Insert),
        2 => vec(quad(), 0..40).prop_map(Change::Extend),
        3 => quad().prop_map(Change::Remove),
        1 => select(every_pattern()).prop_map(Change::RemoveMatching),
        1 => Just(Change::Shrink),
    ]
}

/// Makes a change on both and compares what it reports.
fn apply(dataset: &mut Dataset, model: &mut BTreeSet<Quad>, change: &Change) {
    match change {
        Change::Insert(quad) => assert_eq!(dataset.insert(*quad), model.insert(*quad)),
        Change::Extend(quads) => {
            dataset.extend(quads.iter().copied());
            model.extend(quads);
        }
        Change::Remove(quad) => assert_eq!(dataset.remove(*quad), model.remove(quad)),
        Change::RemoveMatching(pattern) => {
            let count = model.len();
            model.retain(|quad| !pattern.matches(*quad));
            assert_eq!(dataset.remove_matching(*pattern), count - model.len());
        }
        Change::Shrink => dataset.shrink_to_fit(),
    }
}

/// Checks that every order that is kept holds the quads of the model, and the others none.
fn check_rows(dataset: &Dataset, model: &BTreeSet<Quad>) {
    assert_eq!((dataset.len(), dataset.is_empty()), (model.len(), model.is_empty()));
    for order in Order::ALL {
        let rows = dataset.rows.get(order);
        if order.is_in(dataset.indexes()) {
            assert_eq!(rows.len(), model.len(), "{order:?}");
            assert!(model.iter().all(|quad| rows.contains(&Row::new(order, *quad))), "{order:?}");
        } else {
            assert!(rows.is_empty(), "{order:?}");
        }
    }
}

/// Checks what the queries give for a pattern.
fn check_queries(dataset: &Dataset, model: &BTreeSet<Quad>, pattern: Pattern) {
    let matching = || model.iter().copied().filter(|quad| pattern.matches(*quad));
    assert_same(dataset.scan(pattern), &matching().collect(), &pattern);
    assert_same(dataset.subjects(pattern), &matching().map(Quad::subject).collect(), &pattern);
    assert_same(dataset.predicates(pattern), &matching().map(Quad::predicate).collect(), &pattern);
    assert_same(dataset.objects(pattern), &matching().map(Quad::object).collect(), &pattern);
    for graph in dataset.graphs() {
        let expected = matching().filter(|quad| quad.graph() == graph.name()).collect();
        assert_same(graph.scan(pattern), &expected, &(graph.name(), pattern));
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: if cfg!(miri) { 1 } else { 24 }, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn changes_do_what_they_do_to_a_plain_set(
        changes in vec((change(), select(every_pattern())), if cfg!(miri) { 4..8 } else { 0..40 }),
    ) {
        for indexes in tested_indexes() {
            let (mut dataset, mut model) = (Dataset::with_indexes(indexes), BTreeSet::new());
            for (change, pattern) in &changes {
                apply(&mut dataset, &mut model, change);
                check_rows(&dataset, &model);
                check_queries(&dataset, &model, *pattern);
            }
            for quad in every_quad() {
                prop_assert_eq!(dataset.contains(quad), model.contains(&quad));
            }
            // The way in which the quads came does not show.
            let mut single = Dataset::with_indexes(indexes);
            let mut bulk = Dataset::with_indexes(indexes);
            for quad in &model {
                single.insert(*quad);
            }
            bulk.extend(model.iter().rev().copied());
            check_rows(&single, &model);
            check_rows(&bulk, &model);
            prop_assert!(dataset.iter().eq(single.iter()) && dataset.iter().eq(bulk.iter()));
            prop_assert_eq!(dataset.indexes(), indexes);
        }
    }
}

#[test]
fn small_and_large_batches_reach_every_order() {
    let id = |kind, number: usize| TermId::new(kind, u32::try_from(number).unwrap()).unwrap();
    let quad = |number: usize| {
        let graph = if number.is_multiple_of(3) {
            GraphName::Named(rdf::NIL)
        } else {
            GraphName::Default
        };
        Quad::from_checked(id(TermKind::Blank, number), rdf::VALUE, id(TermKind::Literal, number), graph)
    };
    let half = if cfg!(miri) { 80 } else { 1_200 };
    let quads: Vec<Quad> = (0..2 * half).map(quad).collect();
    let few = half / 40;
    let every = [Indexes::default(), Indexes::MINIMAL, Indexes::ALL];
    for indexes in every.into_iter().take(if cfg!(miri) { 1 } else { 3 }) {
        let mut dataset = Dataset::with_indexes(indexes);
        let mut model = BTreeSet::new();
        // The second batch is small and holds a quad that is there and some that are not.
        for batch in [&quads[..half], &quads[half - 1..half + few - 1], &quads[..]] {
            dataset.extend(batch.iter().copied());
            model.extend(batch.iter().copied());
            check_rows(&dataset, &model);
        }
        for pattern in [Pattern::ANY.subject(quads[7].subject()), Pattern::ANY.graph(rdf::NIL)] {
            apply(&mut dataset, &mut model, &Change::RemoveMatching(pattern));
            check_rows(&dataset, &model);
        }
        assert_eq!(dataset.scan(Pattern::ANY.predicate(rdf::VALUE)).count(), model.len());
    }
}

#[test]
fn triples_go_into_the_default_graph() {
    let triples = [
        Triple::new(rdf::NIL, rdf::TYPE, rdf::LIST).unwrap(),
        Triple::new(rdf::LIST, rdf::TYPE, rdf::PROPERTY).unwrap(),
    ];
    let mut dataset = Dataset::from_iter([triples[0]]);
    assert_eq!(dataset.len(), 1);
    dataset.extend(triples);
    assert!(!dataset.insert(triples[0]));
    assert_eq!(dataset.len(), 2);
    assert!(
        triples
            .into_iter()
            .all(|triple| dataset.default_graph().contains(triple) && dataset.contains(triple))
    );
    assert_eq!(dataset.indexes(), Indexes::default());
}

#[test]
fn a_dataset_moves_to_another_dictionary_with_its_orders() {
    let (mut old, mut new) = (Dictionary::new(), Dictionary::new());
    new.iri("http://example.com/first").unwrap();
    let node = old.fresh_blank().unwrap();
    let name = old.iri("http://example.com/name").unwrap();
    let text = old.literal("text", xsd::STRING).unwrap();
    // The positions do not matter for the move either.
    let quads = [
        Quad::new(node, name, text, GraphName::Named(node)).unwrap(),
        Quad::from_checked(text, node, name, GraphName::Named(text)),
    ];
    let dataset = Dataset::with_quads(Indexes::GPOS, &quads);
    let ids = new.merge(&old).unwrap();
    let moved = ids.dataset(&dataset).unwrap();
    assert_eq!((moved.len(), moved.indexes()), (2, Indexes::GPOS));
    assert!(quads.iter().all(|quad| moved.contains(ids.quad(*quad).unwrap())));
    let error = old.compact([node, text]).unwrap().1.dataset(&dataset).unwrap_err();
    assert_eq!((error.kind(), error.term()), (TermErrorKind::UnknownTerm, Some(name)));
}
