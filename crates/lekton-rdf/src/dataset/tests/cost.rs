//! How many rows a query looks at, counted and not timed.

use crate::{
    Dataset,
    GraphName,
    GraphSlot,
    Indexes,
    Pattern,
    Position,
    Quad,
    Slot,
    TermId,
    TermKind,
    dataset::{
        order::Order,
        stretch::{NEAR_ROWS, tally::measure},
        tests::{PRESENT, tested_indexes, tested_patterns},
    },
};
use alloc::vec::Vec;
use std::collections::BTreeSet;

/// The number of quads of the large side of a query.
const MANY: u32 = if cfg!(miri) { 80 } else { 20_000 };

/// The number of quads of the small side.
const FEW: u32 = if cfg!(miri) { 10 } else { 40 };

/// The IRI with this number.
fn id(number: u32) -> TermId {
    TermId::new(TermKind::Iri, 1_000 + number).unwrap()
}

/// The predicate that the queries ask for.
const PREDICATE: TermId = TermId::new(TermKind::Iri, 500).unwrap();
/// A predicate that they do not ask for.
const OTHER_PREDICATE: TermId = TermId::new(TermKind::Iri, 501).unwrap();
/// The object that the queries ask for.
const OBJECT: TermId = TermId::new(TermKind::Iri, 502).unwrap();
/// The graph that the queries ask for.
const GRAPH: TermId = TermId::new(TermKind::Iri, 503).unwrap();

/// The most rows that a query may look at if one order narrows them to `fewest` and `matches` of all rows match.
const fn limit(fewest: usize, matches: usize) -> usize {
    matches + 3 * fewest + NEAR_ROWS + 1
}

/// The three queries of the graph that fix its predicate, its object or both.
fn in_graph() -> [Pattern; 3] {
    let graph = Pattern::ANY.graph(GRAPH);
    [graph.predicate(PREDICATE), graph.object(OBJECT), graph.predicate(PREDICATE).object(OBJECT)]
}

/// Whether the quad with this number on the small side matches the queries, which a few do.
const fn is_match(number: u32) -> bool {
    number % 15 == 7
}

/// Checks the matches of the queries of the graph, and that each looks at few rows.
fn assert_cheap(indexes: Indexes, quads: &[Quad]) {
    let (fewest, matches) = ((0..FEW).count(), (0..FEW).filter(|number| is_match(*number)).count());
    let dataset = Dataset::with_quads(indexes, quads);
    for pattern in in_graph() {
        let (count, read) = measure(|| dataset.scan(pattern).count());
        assert_eq!(count, matches, "{indexes:?} {pattern:?}");
        assert!(read.rows <= limit(fewest, matches), "{indexes:?} {pattern:?} {read:?}");
        let (count, read) = measure(|| dataset.graph(GRAPH).scan(pattern).count());
        assert_eq!(count, matches, "{indexes:?} {pattern:?}");
        assert!(read.rows <= limit(fewest, matches), "{indexes:?} {pattern:?} {read:?}");
    }
}

#[test]
fn a_small_graph_is_searched_without_reading_what_other_graphs_say_about_the_same_terms() {
    // A few quads of a small graph match, and so do all quads of the other graphs.
    let elsewhere = (0..MANY).map(|number| {
        let graph = if number % 2 == 0 {
            GraphName::Named(id(number / 50))
        } else {
            GraphName::Default
        };
        Quad::from_checked(id(number), PREDICATE, OBJECT, graph)
    });
    let here = (0..FEW).map(|number| {
        let (predicate, object) = if is_match(number) {
            (PREDICATE, OBJECT)
        } else {
            (OTHER_PREDICATE, id(number))
        };
        Quad::from_checked(id(number), predicate, object, GraphName::Named(GRAPH))
    });
    let quads: Vec<Quad> = elsewhere.chain(here).collect();
    let by_graph = [Indexes::GSPO, Indexes::GPOS, Indexes::GOSP];
    for indexes in tested_indexes() {
        if by_graph.into_iter().any(|order| indexes.contains(order)) {
            assert_cheap(indexes, &quads);
        }
    }
}

#[test]
fn a_large_graph_is_searched_without_reading_the_quads_that_do_not_match() {
    // The terms stand in a few quads, and still fewer of them are in the large graph.
    let here = (0..MANY).map(|number| Quad::from_checked(id(number), OTHER_PREDICATE, id(number), GraphName::Named(GRAPH)));
    let rare = (0..FEW).map(|number| {
        let graph = if is_match(number) { GRAPH } else { id(number) };
        Quad::from_checked(id(number), PREDICATE, OBJECT, GraphName::Named(graph))
    });
    let quads: Vec<Quad> = here.chain(rare).collect();
    for indexes in [Indexes::default(), Indexes::ALL, Indexes::POSG | Indexes::OSPG | Indexes::GSPO] {
        assert_cheap(indexes, &quads);
    }
}

#[test]
fn searching_every_graph_reads_each_of_them_a_few_times() {
    let graphs = if cfg!(miri) { 20 } else { 500 };
    let quads: Vec<Quad> = (0..graphs)
        .flat_map(|graph| {
            (0..10).map(move |number| {
                let predicate = if number == 5 { PREDICATE } else { id(number) };
                Quad::from_checked(id(graph), predicate, OBJECT, GraphName::Named(id(5_000 + graph)))
            })
        })
        .collect();
    let dataset = Dataset::from_iter(quads);
    let typed = Pattern::ANY.predicate(PREDICATE);
    let (count, read) = measure(|| dataset.graphs().map(|graph| graph.scan(typed).count()).sum::<usize>());
    assert_eq!(count, usize::try_from(graphs).unwrap());
    // Each graph has ten quads, one of which matches. Its name takes a few rows and a search more.
    assert!(read.rows <= (count + 1) * (limit(10, 1) + NEAR_ROWS), "{read:?}");
}

#[test]
fn the_first_match_comes_before_the_shorter_side_is_known() {
    let quads: Vec<Quad> = (0..MANY)
        .map(|number| Quad::from_checked(id(number), PREDICATE, OBJECT, GraphName::Named(GRAPH)))
        .collect();
    let dataset = Dataset::from_iter(quads);
    for pattern in in_graph() {
        let (first, read) = measure(|| dataset.scan(pattern).next());
        assert!(first.is_some());
        assert_eq!((read.rows, read.searches), (1, 1), "{pattern:?}");
    }
}

#[test]
fn a_few_rows_that_do_not_match_cost_no_second_search() {
    let near = u32::try_from(NEAR_ROWS).unwrap();
    // Two orders narrow the query, to all of the rows and to more than that.
    for (elsewhere, searches) in [(near, 1), (near + 1, 2)] {
        let quads = (0..elsewhere).map(|number| Quad::from_checked(id(number), PREDICATE, OBJECT, GraphName::Named(id(number))));
        let here = (0..MANY).map(|number| Quad::from_checked(id(number), OTHER_PREDICATE, OBJECT, GraphName::Named(GRAPH)));
        let dataset: Dataset = quads.chain(here).collect();
        let (count, read) = measure(|| dataset.scan(Pattern::ANY.predicate(PREDICATE).graph(GRAPH)).count());
        assert_eq!((count, read.searches), (0, searches));
    }
}

#[test]
fn named_graphs_are_read_without_the_default_graph() {
    let shared = Slot::Var(3);
    let default = (0..MANY).map(|number| Quad::from_checked(id(number), PREDICATE, OBJECT, GraphName::Default));
    let named = [
        Quad::from_checked(GRAPH, PREDICATE, OBJECT, GraphName::Named(GRAPH)),
        Quad::from_checked(id(1), OTHER_PREDICATE, OBJECT, GraphName::Named(GRAPH)),
    ];
    let quads: Vec<Quad> = default.chain(named).collect();
    let any_named = Pattern::ANY.graph(GraphSlot::AnyNamed);
    let patterns = [
        (any_named, 2),
        (any_named.predicate(PREDICATE), 1),
        (any_named.object(OBJECT), 2),
        (any_named.predicate(PREDICATE).object(OBJECT), 1),
        (Pattern::ANY.subject(shared).graph(GraphSlot::Var(3)), 1),
        (Pattern::ANY.predicate(PREDICATE).subject(shared).graph(GraphSlot::Var(3)), 1),
    ];
    let by_graph = [Indexes::GSPO, Indexes::GPOS, Indexes::GOSP];
    for indexes in tested_indexes()
        .into_iter()
        .filter(|indexes| by_graph.into_iter().any(|order| indexes.contains(order)))
    {
        let dataset = Dataset::with_quads(indexes, &quads);
        for (pattern, matches) in patterns {
            let (count, read) = measure(|| dataset.scan(pattern).count());
            assert_eq!(count, matches, "{indexes:?} {pattern:?}");
            assert!(read.rows <= limit(2, matches), "{indexes:?} {pattern:?} {read:?}");
            for position in [Position::Subject, Position::Predicate, Position::Object, Position::Graph] {
                let (_, read) = measure(|| dataset.terms(position, pattern).count());
                // Each term that is given can take a few rows more to pass.
                assert!(read.rows <= limit(2, matches) + 2 * NEAR_ROWS, "{indexes:?} {pattern:?} {position:?} {read:?}");
            }
        }
    }
}

/// Quads in which some terms are frequent and others are rare in each position.
fn uneven_quads() -> Vec<Quad> {
    let [frequent, second, rare] = PRESENT;
    let quads = (0..if cfg!(miri) { 80 } else { 600 }).map(|number| {
        let subject = if number % 50 == 3 { rare } else { id(number % 40) };
        let predicate = if number % 9 == 0 { rare } else { frequent };
        let object = if number % 7 == 0 { frequent } else { id(number) };
        let graph = match number % 11 {
            0 => GraphName::Named(frequent),
            1 => GraphName::Named(second),
            2 => GraphName::Named(id(number)),
            _ => GraphName::Default,
        };
        Quad::from_checked(subject, predicate, object, graph)
    });
    quads.collect::<BTreeSet<Quad>>().into_iter().collect()
}

/// The number of rows that a pattern leaves in an order, by the terms at its first positions.
fn rows_left(order: Order, pattern: Pattern, quads: &[Quad]) -> usize {
    let mut narrowed = Pattern::ANY;
    for position in order.positions() {
        let before = narrowed;
        narrowed = match position {
            Position::Subject => narrowed.subject(pattern.subject_slot()),
            Position::Predicate => narrowed.predicate(pattern.predicate_slot()),
            Position::Object => narrowed.object(pattern.object_slot()),
            Position::Graph => narrowed.graph(pattern.graph_slot()),
        };
        if pattern.fixed_bits(position).is_none() {
            narrowed = if position == Position::Graph && pattern.excludes_default_graph() {
                before.graph(GraphSlot::AnyNamed)
            } else {
                before
            };
            break;
        }
    }
    quads.iter().filter(|quad| narrowed.matches(**quad)).count()
}

#[test]
fn no_order_that_is_kept_would_have_been_much_better() {
    let quads = uneven_quads();
    let patterns: Vec<(Pattern, usize, [usize; 6])> = tested_patterns()
        .into_iter()
        .map(|pattern| {
            let matches = quads.iter().filter(|quad| pattern.matches(**quad)).count();
            (pattern, matches, Order::ALL.map(|order| rows_left(order, pattern, &quads)))
        })
        .collect();
    for indexes in tested_indexes() {
        let dataset = Dataset::with_quads(indexes, &quads);
        for (pattern, matches, left) in &patterns {
            let kept = Order::ALL.into_iter().zip(left).filter(|(order, _)| order.is_in(indexes));
            let fewest = kept.map(|(_, left)| *left).min().unwrap();
            let (count, read) = measure(|| dataset.scan(*pattern).count());
            assert_eq!(count, *matches, "{indexes:?} {pattern:?}");
            assert!(
                read.rows <= limit(fewest, count),
                "{indexes:?} {pattern:?} {read:?}, {fewest} in the best order"
            );
        }
    }
}

#[test]
fn equal_terms_side_by_side_are_passed_by_the_cheaper_way() {
    let quads: Vec<Quad> = (0..MANY)
        .map(|number| Quad::from_checked(id(number / 4), id(5_000 + number % 2), id(number), GraphName::Default))
        .collect();
    let dataset = Dataset::from_iter(quads);
    // The groups of four are stepped over.
    let (count, read) = measure(|| dataset.subjects(Pattern::ANY).count());
    assert_eq!(count, usize::try_from(MANY / 4).unwrap());
    assert_eq!(read.searches, 1);
    assert!(read.rows <= 9 * count, "{read:?}");
    // The two large ones are jumped over, although the graph is fixed too.
    for pattern in [Pattern::ANY, Pattern::ANY.default_graph(), Pattern::ANY.graph(GraphSlot::Var(0))] {
        let (count, read) = measure(|| dataset.predicates(pattern).count());
        assert_eq!(count, 2);
        // Stepping over a group ends after a few rows, however large it is.
        assert!(read.rows <= 40, "{pattern:?} {read:?}");
    }
}

#[test]
fn the_terms_of_a_small_graph_are_found_in_the_graph() {
    // Every quad of the default graph has a predicate of its own, so jumping from one to the next reads all of them.
    let elsewhere = (0..MANY).map(|number| Quad::from_checked(id(1), id(number), id(2), GraphName::Default));
    let last = id(MANY - 1);
    let here = [last, id(MANY / 2)].map(|predicate| Quad::from_checked(id(1), predicate, id(2), GraphName::Named(GRAPH)));
    let dataset: Dataset = elsewhere.chain(here).collect();
    let (found, read) = measure(|| dataset.predicates(Pattern::ANY.graph(GRAPH)).collect::<Vec<_>>());
    assert_eq!(found, [id(MANY / 2), last]);
    assert!(read.rows <= limit(2, 2), "{read:?}");
}

#[test]
fn a_term_that_the_pattern_fixes_takes_one_row() {
    let quads: Vec<Quad> = (0..FEW)
        .map(|number| Quad::from_checked(id(number), PREDICATE, OBJECT, GraphName::Default))
        .collect();
    let dataset = Dataset::from_iter(quads);
    let (found, read) = measure(|| dataset.predicates(Pattern::ANY.predicate(PREDICATE)).collect::<Vec<_>>());
    assert_eq!((found.as_slice(), read.rows), ([PREDICATE].as_slice(), 1));
}
