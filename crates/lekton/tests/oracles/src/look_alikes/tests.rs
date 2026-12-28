//! The graphs have the properties that the verdicts rest on.

use crate::{
    isomorphism::Verdict,
    look_alikes::{Graph, LookAlikes, look_alikes},
};
use std::collections::BTreeSet;

/// The neighbours of each node.
fn neighbours(graph: &Graph) -> Vec<BTreeSet<usize>> {
    let mut neighbours = vec![BTreeSet::new(); graph.node_count()];
    for (one, other) in graph.edges() {
        neighbours[*one].insert(*other);
        neighbours[*other].insert(*one);
    }
    neighbours
}

/// The different numbers of common neighbours of two nodes that are joined, and of two that are not.
fn common_neighbours(graph: &Graph) -> [BTreeSet<usize>; 2] {
    let neighbours = neighbours(graph);
    let mut numbers = [BTreeSet::new(), BTreeSet::new()];
    for one in 0..graph.node_count() {
        for other in one + 1..graph.node_count() {
            let is_apart = usize::from(!neighbours[one].contains(&other));
            numbers[is_apart].insert(neighbours[one].intersection(&neighbours[other]).count());
        }
    }
    numbers
}

/// The number of groups of four nodes that are all joined to each other.
fn cliques_of_four(graph: &Graph) -> usize {
    let neighbours = neighbours(graph);
    // Two joined nodes and two joined common neighbours of them are such a group, which each of its six edges finds.
    let found = |(one, other): &(usize, usize)| {
        let common: BTreeSet<usize> = neighbours[*one].intersection(&neighbours[*other]).copied().collect();
        common.iter().map(|node| neighbours[*node].intersection(&common).count()).sum::<usize>() / 2
    };
    graph.edges().iter().map(found).sum::<usize>() / 6
}

/// The pair of this name.
fn named(name: &str) -> LookAlikes {
    look_alikes().into_iter().find(|pair| pair.name == name).unwrap()
}

#[test]
fn the_graphs_of_a_pair_agree_in_every_simple_count() {
    let pairs = look_alikes();
    assert_eq!(pairs.len(), 63);
    assert_eq!(pairs.iter().map(|pair| &pair.name).collect::<BTreeSet<_>>().len(), pairs.len());
    for LookAlikes { name, left, right, .. } in &pairs {
        assert_eq!((left.node_count(), left.edges().len()), (right.node_count(), right.edges().len()), "{name}");
        assert_eq!(left.colours(), right.colours(), "{name}");
        let degrees = |graph: &Graph| neighbours(graph).iter().map(BTreeSet::len).collect::<Vec<_>>();
        assert_eq!(degrees(left), degrees(right), "{name}");
    }
}

#[test]
fn strongly_regular_graphs_have_the_published_numbers() {
    for (name, node_count, joined, apart) in [
        ("rook-shrikhande", 16, 2, 2),
        ("latin-cyclic-klein", 16, 4, 6),
        ("triangular-chang-1", 28, 6, 4),
        ("chang-2-chang-3", 28, 6, 4),
        ("paley-29", 29, 6, 7),
    ] {
        let LookAlikes { left, right, .. } = named(name);
        for graph in [left, right] {
            assert_eq!(graph.node_count(), node_count, "{name}");
            assert_eq!(common_neighbours(&graph), [BTreeSet::from([joined]), BTreeSet::from([apart])], "{name}");
        }
    }
    // Two points have one line in common, and a point and a line nothing.
    let plane = named("plane-3").left;
    assert_eq!((plane.node_count(), plane.edges().len()), (26, 52));
    assert_eq!(common_neighbours(&plane), [BTreeSet::from([0]), BTreeSet::from([0, 1])]);
}

#[test]
fn a_count_that_a_comparison_does_not_make_tells_two_pairs_apart() {
    // The rows, the columns and, in a Latin square, the symbols are such groups, and so are the squares of order 2 inside.
    for (name, left_count, right_count) in [("rook-shrikhande", 8, 0), ("latin-cyclic-klein", 16, 24)] {
        let LookAlikes { verdict, left, right, .. } = named(name);
        assert_eq!(verdict, Verdict::Distinct);
        assert_eq!((cliques_of_four(&left), cliques_of_four(&right)), (left_count, right_count), "{name}");
    }
}

#[test]
fn a_group_of_a_vertex_with_three_edges_has_ten_nodes() {
    let pair = named("petersen-by-role-one-twist");
    assert_eq!((pair.left.node_count(), pair.left.edges().len()), (100, 150));
    assert_eq!(pair.left.colours().iter().filter(|colour| **colour == 0).count(), 40);
    // One twist exchanges two links and nothing else.
    let moved = pair.right.edges().iter().filter(|edge| !pair.left.edges().contains(edge)).count();
    assert_eq!(moved, 2);
}
