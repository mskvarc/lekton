//! The construction of Cai, Fuerer and Immerman ("An optimal lower bound on the number of variables for graph
//! identification", 1992).
//!
//! Every node of a connected base graph becomes a group of nodes, and every edge becomes two links between two groups, which
//! are straight or twisted. The graph depends only on whether the number of twisted edges is even. Counting neighbours,
//! even of several marked nodes at once, does not tell the two cases apart unless the base graph is small.

use crate::look_alikes::Graph;

/// A connected graph that the construction starts from.
#[derive(Debug, Clone)]
pub(super) struct Base {
    /// The number of its vertices.
    vertex_count: usize,
    /// Its edges.
    edges: Vec<(usize, usize)>,
}

/// What the colour of a node says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Colours {
    /// The vertex of the base that it comes from.
    Vertex,
    /// Whether it is a middle node or an outer one.
    Role,
}

/// A node of the constructed graph.
enum Node {
    /// One for each even choice of the edges at a vertex.
    Middle {
        /// The vertex.
        vertex: usize,
        /// The chosen edges.
        chosen: Vec<usize>,
    },
    /// Two for each end of an edge, one for a choice with the edge and one for a choice without it.
    Outer {
        /// The vertex at this end.
        vertex: usize,
        /// The edge.
        edge: usize,
        /// Which of the two it is.
        is_chosen: bool,
    },
}

impl Base {
    /// So many vertices, each joined to every other one.
    pub(super) fn complete(vertex_count: usize) -> Base {
        let edges = (0..vertex_count).flat_map(|one| (one + 1..vertex_count).map(move |other| (one, other)));
        Base {
            vertex_count,
            edges: edges.collect(),
        }
    }

    /// Two groups of vertices, each vertex joined to every one of the other group.
    pub(super) fn bipartite(first: usize, second: usize) -> Base {
        let edges = (0..first).flat_map(|one| (first..first + second).map(move |other| (one, other)));
        Base {
            vertex_count: first + second,
            edges: edges.collect(),
        }
    }

    /// An outer cycle of `count` vertices, each joined to one of as many inner vertices, which are joined over a distance of
    /// `step`. With 5 and 2 it is the Petersen graph, and with 10 and 3 the Desargues graph.
    pub(super) fn generalized_petersen(count: usize, step: usize) -> Base {
        let of_place = |place: usize| {
            [
                (place, (place + 1) % count),
                (place, count + place),
                (count + place, count + (place + step) % count),
            ]
        };
        Base {
            vertex_count: 2 * count,
            edges: (0..count).flat_map(of_place).collect(),
        }
    }

    /// The number of edges.
    pub(super) const fn edge_count(&self) -> usize {
        self.edges.len()
    }

    /// The graph with these edges of the base twisted.
    pub(super) fn graph(&self, twisted: &[usize], colours: Colours) -> Graph {
        let nodes: Vec<Node> = (0..self.vertex_count).flat_map(|vertex| self.nodes_of(vertex)).collect();
        let colour = |node: &Node| match (colours, node) {
            (Colours::Vertex, Node::Middle { vertex, .. } | Node::Outer { vertex, .. }) => *vertex,
            (Colours::Role, Node::Middle { .. }) => 0,
            (Colours::Role, Node::Outer { .. }) => 1,
        };
        let coloured = nodes.iter().map(colour).collect();
        Graph::of_rule(&nodes, |one, other| match (one, other) {
            (Node::Middle { vertex, chosen }, Node::Outer { vertex: end, edge, is_chosen })
            | (Node::Outer { vertex: end, edge, is_chosen }, Node::Middle { vertex, chosen }) => vertex == end && chosen.contains(edge) == *is_chosen,
            (
                Node::Outer { vertex, edge, is_chosen },
                Node::Outer {
                    vertex: other_vertex,
                    edge: other_edge,
                    is_chosen: is_other_chosen,
                },
            ) => vertex != other_vertex && edge == other_edge && (is_chosen == is_other_chosen) != twisted.contains(edge),
            (Node::Middle { .. }, Node::Middle { .. }) => false,
        })
        .with_colours(coloured)
    }

    /// The group of nodes of a vertex.
    fn nodes_of(&self, vertex: usize) -> Vec<Node> {
        let edges = || {
            self.edges
                .iter()
                .enumerate()
                .filter(|(_, ends)| ends.0 == vertex || ends.1 == vertex)
                .map(|(edge, _)| edge)
        };
        let mut choices = vec![Vec::new()];
        for edge in edges() {
            let with_edge: Vec<Vec<usize>> = choices.iter().map(|chosen| chosen.iter().copied().chain([edge]).collect()).collect();
            choices.extend(with_edge);
        }
        let even = choices.into_iter().filter(|chosen| chosen.len().is_multiple_of(2));
        let middle = even.map(|chosen| Node::Middle { vertex, chosen });
        let outer = edges().flat_map(|edge| [false, true].map(|is_chosen| Node::Outer { vertex, edge, is_chosen }));
        middle.chain(outer).collect()
    }
}
