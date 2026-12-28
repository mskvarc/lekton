//! That every part of a comparison takes its steps. The budget is all that protects a caller from hostile input.

use crate::{
    Dataset,
    Dictionary,
    GraphName,
    Quad,
    TermId,
    iso::{
        IsoError,
        IsoErrorKind,
        Options,
        budget::{Budget, DEFAULT_STEPS_PER_USE, Limit},
        components::{Components, Span},
        incidence::Incidence,
        partition::Partition,
        refinement::{Refined, Refinement},
        sides::{Side, Sides},
        tests::{numbered, statements, statements_between},
    },
    vocab::rdf,
};
use alloc::{string::ToString, vec::Vec};

/// Statements between numbered nodes, each with its subject, its object and the name of its graph.
type Links = Vec<(usize, usize, Option<usize>)>;

/// The steps of a part of a comparison, which has to refuse to run with one step less.
fn steps<T>(mut part: impl FnMut(&mut Budget) -> Option<T>) -> u64 {
    let mut budget = Budget::new(Limit::None, 0);
    assert!(part(&mut budget).is_some());
    let taken = budget.taken();
    assert!(part(&mut Budget::new(Limit::Steps(taken), 0)).is_some());
    assert!(part(&mut Budget::new(Limit::Steps(taken - 1), 0)).is_none());
    taken
}

/// A ring of ten blank nodes on both sides.
fn rings() -> (Sides<Incidence>, Sides<Vec<Quad>>) {
    let quads = statements(&(0..10).map(|node| (node, (node + 1) % 10)).collect::<Vec<_>>());
    let both = Sides {
        first: quads.clone(),
        second: quads,
    };
    let graphs = both.try_map(|quads| Incidence::new(quads, &mut Budget::new(Limit::None, 0))).unwrap();
    (graphs, both)
}

#[test]
fn building_a_graph_takes_a_step_for_each_statement_and_two_for_each_use_of_a_blank_node() {
    let (_, both) = rings();
    assert_eq!(steps(|budget| Incidence::new(&both.first, budget).ok()), 10 + 2 * 20);
}

#[test]
fn the_first_classes_take_a_step_for_each_statement_and_each_node_of_both_graphs() {
    let (graphs, both) = rings();
    assert_eq!(steps(|budget| Partition::new(&graphs, &both, budget).ok().flatten()), 2 * 10 + 2 * 20);
}

#[test]
fn counting_edges_takes_a_step_for_each_edge_and_each_node_at_its_end() {
    let (graphs, both) = rings();
    let refine = |budget: &mut Budget| {
        let mut partition = Partition::new(&graphs, &both, &mut Budget::new(Limit::None, 0)).unwrap().unwrap();
        let mut refinement = Refinement::new(20);
        refinement.enqueue(1).unwrap();
        refinement
            .run(&mut partition, &graphs, budget)
            .ok()
            .filter(|refined| *refined == Refined::Stable)
    };
    assert_eq!(steps(refine), 2 * (20 + 10));
}

#[test]
fn finding_components_takes_a_step_for_each_node_and_each_edge_of_each_statement_it_meets() {
    let (graphs, both) = rings();
    let partition = Partition::new(&graphs, &both, &mut Budget::new(Limit::None, 0)).unwrap().unwrap();
    let span = Span {
        starts: Sides::default(),
        length: 10,
    };
    // Each node is looked at, sorted, and meets two statements with two edges.
    let split = |budget: &mut Budget| Components::new(10).split(span, &partition, &graphs, budget).ok().flatten();
    assert_eq!(steps(split), 2 * (10 + 10 + 10 * 2 * 2));
}

#[test]
fn undoing_a_split_takes_a_step_for_each_node_that_goes_back() {
    let (graphs, both) = rings();
    let undo = |budget: &mut Budget| {
        let mut partition = Partition::new(&graphs, &both, &mut Budget::new(Limit::None, 0)).unwrap().unwrap();
        partition.split(0, 0..4, 3..7).unwrap();
        partition.split(2, 0..1, 3..4).unwrap();
        partition.undo(2, budget).ok()
    };
    assert_eq!(steps(undo), 4 + 1);
}

/// The smallest budget that is enough to compare two datasets of blank nodes.
///
/// The numbers of the nodes of the second one are turned round, so that the datasets do not have the same ids.
fn enough(first: &[(u8, u8)], second: &[(u8, u8)], expected: bool) -> u64 {
    let turned: Vec<(u8, u8)> = second.iter().map(|(from, to)| (u8::MAX - from, u8::MAX - to)).collect();
    let (dictionary, _) = numbered(0);
    let [first, second] = [statements(first), statements(&turned)].map(Dataset::from_iter);
    let compare = |steps: u64| Options::new().budget(steps).isomorphic(first.view(&dictionary), second.view(&dictionary));
    let (mut least, mut most) = (0, 1 << 20);
    while least < most {
        let middle = u64::midpoint(least, most);
        match compare(middle) {
            Ok(answer) => {
                assert_eq!(answer, expected);
                most = middle;
            }
            Err(error) => {
                assert_eq!((error.kind(), error.budget()), (IsoErrorKind::BudgetExceeded, Some(middle)));
                least = middle + 1;
            }
        }
    }
    least
}

/// Rings of these lengths, one after the other.
fn rings_of(lengths: &[u8]) -> Vec<(u8, u8)> {
    let starts = lengths.iter().scan(0, |next, length| {
        let start = *next;
        *next += length;
        Some(start)
    });
    let ring = |(start, length): (u8, &u8)| {
        let length = *length;
        (0..length).map(move |step| (start + step, start + (step + 1) % length))
    };
    starts.zip(lengths).flat_map(ring).collect()
}

#[test]
fn no_pass_of_a_comparison_is_free() {
    // A pass that takes no steps changes these numbers. A better algorithm changes them too, and then they are set anew.
    let chain: Vec<(u8, u8)> = (0..9).map(|node| (node, node + 1)).collect();
    let rings = rings_of(&[3, 6, 3]);
    let distance = |from: u8, to: u8| ((to / 4 + 4 - from / 4) % 4, (to % 4 + 4 - from % 4) % 4);
    let pairs = || (0..16_u8).flat_map(|from| (0..16_u8).map(move |to| (from, to))).filter(|(from, to)| from != to);
    // Two graphs with 16 nodes of 6 neighbours, where any two nodes have two of them in common. Only a search tells them apart.
    let rook: Vec<(u8, u8)> = pairs()
        .filter(|(from, to)| distance(*from, *to).0 == 0 || distance(*from, *to).1 == 0)
        .collect();
    let links = [(0, 1), (0, 3), (1, 0), (3, 0), (1, 1), (3, 3)];
    let shrikhande: Vec<(u8, u8)> = pairs().filter(|(from, to)| links.contains(&distance(*from, *to))).collect();
    let beside = |graphs: [&Vec<(u8, u8)>; 3]| -> Vec<(u8, u8)> {
        let moved = |(place, links): (u8, &Vec<(u8, u8)>)| links.iter().map(|(from, to)| (from + place * 16, to + place * 16)).collect::<Vec<_>>();
        (0..).zip(graphs).flat_map(moved).collect()
    };
    // The second dataset has its components in the opposite order, so that two of a kind meet the third one first.
    let both_kinds = beside([&rook, &shrikhande, &shrikhande]);
    let cases = [
        (&chain, &chain, true, 397),
        (&rings, &rings, true, 782),
        (&rings, &rings_of(&[4, 4, 4]), false, 456),
        (&rook, &rook, true, 8_407),
        (&rook, &shrikhande, false, 316_356),
        (&both_kinds, &both_kinds, true, 399_535),
    ];
    for (first, second, expected, steps) in cases.into_iter().take(if cfg!(miri) { 1 } else { 6 }) {
        assert_eq!(enough(first, second, expected), steps);
    }
}

/// Two documents that were read from one text have the same numbers for everything, and not the same ids.
#[test]
fn nodes_with_the_same_numbers_are_matched_without_a_search() {
    let edges: Vec<(u8, u8)> = (0..16).flat_map(|from| (0..16).map(move |to| (from, to))).collect();
    let datasets = [0, 1000].map(|skipped| {
        let (dictionary, nodes) = numbered(skipped);
        let dataset = Dataset::from_iter(statements_between(&nodes, &edges));
        (dictionary, nodes, dataset)
    });
    let [(first_dictionary, first_nodes, first), (second_dictionary, second_nodes, second)] = &datasets;
    // Once to sort the statements of each dataset, and once to compare them.
    let options = Options::new().budget(3 * edges.len() as u64);
    let bijection = options
        .bijection(first.view(first_dictionary), second.view(second_dictionary))
        .unwrap()
        .unwrap();
    assert_eq!(bijection.len(), 16);
    for (node, partner) in first_nodes.iter().zip(second_nodes).take(16) {
        assert_ne!(node, partner);
        assert_eq!(bijection.get(*node), Some(*partner));
    }
}

#[test]
fn easy_datasets_take_no_more_steps_than_the_default_has_for_each_use_of_a_blank_node() {
    const COUNT: usize = if cfg!(miri) { 24 } else { 240 };
    let mut dictionary = Dictionary::new();
    let nodes: Vec<TermId> = (0..4 * COUNT).map(|_| dictionary.fresh_blank().unwrap()).collect();
    // Each statement holds one, two or three blank nodes, and nothing but the links tells the nodes apart.
    let ring = |length: usize| move |place: usize| (place, place / length * length + (place + 1) % length);
    let both_ways = |(from, to): (usize, usize), graph: Option<usize>| [(from, to, graph), (to, from, graph)];
    let families: [(&str, Links); 7] = [
        (
            "separate statements",
            (0..COUNT).map(|place| (3 * place, 3 * place + 1, Some(3 * place + 2))).collect(),
        ),
        ("chain", (1..COUNT).map(|place| (place - 1, place, None)).collect()),
        ("ring", (0..COUNT).flat_map(|place| both_ways(ring(COUNT)(place), None)).collect()),
        (
            "ring with a graph for each link",
            (0..COUNT).flat_map(|place| both_ways(ring(COUNT)(place), Some(COUNT + place))).collect(),
        ),
        ("rings of 12", (0..COUNT).flat_map(|place| both_ways(ring(12)(place), None)).collect()),
        (
            "rings of 12, each in a graph",
            (0..COUNT).flat_map(|place| both_ways(ring(12)(place), Some(COUNT + place / 12))).collect(),
        ),
        ("loops", (0..COUNT).map(|place| (place, place, None)).collect()),
    ];
    for (name, statements) in families.into_iter().take(if cfg!(miri) { 1 } else { 7 }) {
        let dataset = |place: &dyn Fn(usize) -> usize| {
            let node = |number: usize| nodes[place(number)];
            let quads = statements.iter().map(|(subject, object, graph)| {
                let graph = graph.map_or(GraphName::Default, |name| GraphName::Named(node(name)));
                Quad::from_checked(node(*subject), rdf::VALUE, node(*object), graph)
            });
            Dataset::from_iter(quads)
        };
        // The factor has no divisor in common with the number of nodes, so the second dataset has them in another order.
        let (first, second) = (dataset(&|number| number), dataset(&|number| (number * 77 + 5) % (4 * COUNT)));
        let uses = first.iter().flat_map(Quad::terms).filter(|term| term.is_blank()).count();
        let options = Options::new().budget(uses as u64 * DEFAULT_STEPS_PER_USE);
        assert_eq!(options.isomorphic(first.view(&dictionary), second.view(&dictionary)), Ok(true), "{name}");
    }
}

#[test]
fn an_error_names_the_budget_that_ran_out() {
    let mut budget = Budget::new(Limit::Default, 10);
    assert_eq!(budget.exceeded(), None);
    assert!(budget.spend(100_000_700).is_ok());
    assert_eq!(budget.exceeded(), None);
    assert!(budget.spend(1).is_err());
    assert_eq!(budget.exceeded(), Some(100_000_700));

    let error = IsoError::unfinished(&budget, 10);
    assert_eq!((error.kind(), error.budget()), (IsoErrorKind::BudgetExceeded, Some(100_000_700)));
    assert!(error.to_string().contains("100000700"), "{error}");
    assert_eq!(IsoError::unknown_term(Side::First, rdf::TYPE).budget(), None);
}

#[test]
fn a_budget_gives_as_many_steps_as_it_has() {
    let mut budget = Budget::new(Limit::Steps(5), 1000);
    assert!(budget.spend(3).is_ok());
    assert!(budget.spend(2).is_ok());
    assert!(budget.spend(0).is_ok());
    assert!(budget.spend(1).is_err());
    assert!(budget.spend(0).is_err());
    assert!(Budget::new(Limit::None, 0).spend(usize::MAX).is_ok());
    // The default grows with the input, so that a large dataset does not run out of steps for its size alone.
    let steps = 70 * 10_000_000;
    assert!(Budget::new(Limit::Default, 10_000_000).spend(steps).is_ok());
    assert!(Budget::new(Limit::Default, 10).spend(steps).is_err());
}
