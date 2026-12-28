//! Regular graphs that only one mapping turns into themselves.

use crate::look_alikes::graph::Graph;

/// The Frucht graph, a ring of 12 nodes with a chord from each. Every node has three neighbours, and no two can be exchanged.
/// So a node has 12 candidates and one partner.
#[must_use]
pub fn frucht() -> Graph {
    let chords = [(0, 7), (1, 11), (2, 10), (3, 5), (4, 9), (6, 8)];
    let nodes: Vec<usize> = (0..12).collect();
    Graph::of_rule(&nodes, |one, other| {
        (one + 1) % 12 == *other || (other + 1) % 12 == *one || chords.contains(&(*one, *other))
    })
}
