//! Tests of the parts of the comparison, and of quads that break the position rule of RDF.

use crate::{
    Dataset,
    Dictionary,
    GraphName,
    Quad,
    TermId,
    dictionary::numbering::Numbering,
    iso::{
        Options,
        budget::{Budget, Limit},
        incidence::Incidence,
        partition::Partition,
        refinement::{Refined, Refinement},
        sides::{Side, Sides},
    },
    vocab::{rdf, xsd},
};
use alloc::{vec, vec::Vec};
use proptest::{collection::vec, prelude::*};
use std::collections::BTreeMap;

mod matching;
mod steps;

/// A dictionary with a blank node for each number, whose ids start after `skipped` others.
fn numbered(skipped: u32) -> (Dictionary, Vec<TermId>) {
    let mut dictionary = Dictionary::with_numbering(Numbering::after(skipped));
    let nodes = (0..=u8::MAX).map(|_| dictionary.fresh_blank().unwrap()).collect();
    (dictionary, nodes)
}

/// Statements between blank nodes of `numbered(0)`, each given by the numbers of the subject and the object.
fn statements(edges: &[(u8, u8)]) -> Vec<Quad> {
    statements_between(&numbered(0).1, edges)
}

/// Statements between these nodes, each given by the numbers of the subject and the object.
fn statements_between(nodes: &[TermId], edges: &[(u8, u8)]) -> Vec<Quad> {
    let mut quads: Vec<Quad> = edges
        .iter()
        .map(|(subject, object)| Quad::from_checked(nodes[usize::from(*subject)], rdf::VALUE, nodes[usize::from(*object)], GraphName::Default))
        .collect();
    quads.sort_unstable();
    quads.dedup();
    quads
}

/// The number of edges of a node at each position to each class.
fn surroundings(side: Side, node: u32, partition: &Partition, graph: &Incidence) -> BTreeMap<(u32, u8), usize> {
    let mut counts = BTreeMap::new();
    for edge in graph.edges(node).unwrap() {
        let class = partition.class_of(side, edge.node).unwrap();
        *counts.entry((class, edge.position as u8)).or_default() += 1;
    }
    counts
}

/// The class of each node of both graphs.
fn classes(partition: &Partition, node_count: u32) -> Vec<(u32, u32)> {
    let class_of = |node| [Side::First, Side::Second].map(|side| partition.class_of(side, node).unwrap());
    (0..node_count).map(class_of).map(|[first, second]| (first, second)).collect()
}

proptest! {
    #![proptest_config(ProptestConfig { cases: if cfg!(miri) { 2 } else { 512 }, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn nodes_of_a_stable_class_have_equal_surroundings(edges in vec((0..12_u8, 0..12_u8), 1..30), chosen in 0..12_u32) {
        let quads = statements(&edges);
        let both = Sides { first: quads.clone(), second: quads };
        let mut budget = Budget::new(Limit::None, 0);
        let graphs = both.try_map(|quads| Incidence::new(quads, &mut budget)).unwrap();
        let node_count = graphs.first.node_count().unwrap();
        let mut partition = Partition::new(&graphs, &both, &mut budget).unwrap().unwrap();
        let mut refinement = Refinement::new(node_count);
        for class in 1..partition.count().unwrap() {
            refinement.enqueue(class).unwrap();
        }
        assert_eq!(refinement.run(&mut partition, &graphs, &mut budget).unwrap(), Refined::Stable);

        // Once as it is, and once after a node was told apart.
        let before = (partition.count().unwrap(), classes(&partition, node_count));
        for round in 0..2 {
            for class in 0..partition.count().unwrap() {
                let of_side = |side| {
                    let nodes = partition.nodes(side, class).unwrap();
                    nodes.iter().map(|node| surroundings(side, *node, &partition, graphs.of(side))).collect::<Vec<_>>()
                };
                let (first, second) = (of_side(Side::First), of_side(Side::Second));
                assert_eq!(first.len(), second.len());
                assert!(first.iter().chain(&second).all(|other| *other == first[0]));
            }
            let node = chosen % u32::try_from(graphs.first.blanks().len()).unwrap();
            if round == 0 && partition.only_partner(node).unwrap().is_none() {
                let class = partition.class_of(Side::First, node).unwrap();
                let pair = partition.split(class, [node].into_iter(), [node].into_iter()).unwrap();
                refinement.enqueue(pair).unwrap();
                assert_eq!(refinement.run(&mut partition, &graphs, &mut budget).unwrap(), Refined::Stable);
            }
        }
        partition.undo(before.0, &mut budget).unwrap();
        assert_eq!((partition.count().unwrap(), classes(&partition, node_count)), before);
    }
}

#[test]
fn any_term_may_stand_in_any_position() {
    let mut dictionary = Dictionary::new();
    let blanks: Vec<TermId> = (0..8).map(|_| dictionary.fresh_blank().unwrap()).collect();
    let text = dictionary.literal("a", xsd::STRING).unwrap();
    let quads = |[a, b, c, d]: [TermId; 4]| {
        vec![
            Quad::from_checked(a, b, c, GraphName::Named(d)),
            Quad::from_checked(text, a, text, GraphName::Named(text)),
            Quad::from_checked(b, b, a, GraphName::Default),
            Quad::from_checked(text, c, d, GraphName::Named(c)),
        ]
    };
    let first = quads([blanks[0], blanks[1], blanks[2], blanks[3]]);
    let second = quads([blanks[7], blanks[4], blanks[6], blanks[5]]);
    // The predicate and the graph of the first quad change places.
    let mut other = second.clone();
    other[0] = Quad::from_checked(blanks[7], blanks[5], blanks[6], GraphName::Named(blanks[4]));
    let [first, second, other] = [first, second, other].map(Dataset::from_iter);
    let options = Options::new();
    let bijection = options.bijection(first.view(&dictionary), second.view(&dictionary)).unwrap().unwrap();
    let pairs: Vec<_> = bijection.iter().collect();
    assert_eq!(
        pairs,
        [(blanks[0], blanks[7]), (blanks[1], blanks[4]), (blanks[2], blanks[6]), (blanks[3], blanks[5])]
    );
    assert_eq!(options.isomorphic(first.view(&dictionary), other.view(&dictionary)), Ok(false));
}
