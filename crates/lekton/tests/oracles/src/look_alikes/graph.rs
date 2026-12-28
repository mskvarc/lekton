//! Undirected graphs.

use lekton_rdf::{
    Document,
    TermError,
    TermId,
    Triple,
    vocab::{rdf, xsd},
};

/// An undirected graph whose nodes are the numbers from 0 on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Graph {
    /// The number of nodes.
    node_count: usize,
    /// The two nodes of each edge, the smaller number first.
    edges: Vec<(usize, usize)>,
    /// The colour of each node, or nothing if the graph has no colours.
    colours: Vec<usize>,
}

impl Graph {
    /// The graph of some nodes, two of which are joined if `is_joined` says so.
    pub(super) fn of_rule<T>(nodes: &[T], is_joined: impl Fn(&T, &T) -> bool) -> Graph {
        let numbered = || nodes.iter().enumerate();
        let joined_later = |(number, node)| {
            let later = numbered().skip(number + 1);
            later
                .filter(|(_, other)| is_joined(node, other))
                .map(|(other, _)| (number, other))
                .collect::<Vec<_>>()
        };
        Graph {
            node_count: nodes.len(),
            edges: numbered().flat_map(joined_later).collect(),
            colours: Vec::new(),
        }
    }

    /// The graph with these edges, or `None` if one of them has a node that is not there.
    #[must_use]
    pub fn of_edges(node_count: usize, edges: impl IntoIterator<Item = (usize, usize)>) -> Option<Graph> {
        let mut edges: Vec<(usize, usize)> = edges.into_iter().map(|(one, two)| (one.min(two), one.max(two))).collect();
        edges.sort_unstable_by_key(|(one, two)| (*two, *one));
        edges.dedup();
        edges.iter().all(|(_, two)| *two < node_count).then_some(Graph {
            node_count,
            edges,
            colours: Vec::new(),
        })
    }

    /// A document with a statement for each direction of each edge and one for each colour, and the blank node of each number. The
    /// nodes and the statements come in an order that `seed` decides, which is not 0.
    ///
    /// # Errors
    ///
    /// The document has no room for the terms.
    pub fn document(&self, seed: u64) -> Result<(Document, Vec<TermId>), TermError> {
        let mut random = seed;
        let mut document = Document::new();
        let mut nodes = (0..self.node_count).map(|_| document.fresh_blank()).collect::<Result<Vec<TermId>, _>>()?;
        shuffle(&mut nodes, &mut random);
        let mut triples = Vec::new();
        for (one, two) in &self.edges {
            // Every edge is between two nodes of the graph.
            if let (Some(one), Some(two)) = (nodes.get(*one), nodes.get(*two)) {
                triples.push(Triple::new(*one, rdf::REST, *two)?);
                triples.push(Triple::new(*two, rdf::REST, *one)?);
            }
        }
        for (node, colour) in nodes.iter().zip(&self.colours) {
            let colour = document.literal(&colour.to_string(), xsd::INTEGER)?;
            triples.push(Triple::new(*node, rdf::VALUE, colour)?);
        }
        shuffle(&mut triples, &mut random);
        document.insert_all(triples)?;
        Ok((document, nodes))
    }

    /// The graph with a colour for each node.
    #[must_use]
    pub fn with_colours(self, colours: Vec<usize>) -> Graph {
        Graph { colours, ..self }
    }

    /// Both graphs side by side, without an edge between them and without colours.
    #[must_use]
    pub fn beside(&self, other: &Graph) -> Graph {
        let moved = other.edges.iter().map(|(one, two)| (one + self.node_count, two + self.node_count));
        Graph {
            node_count: self.node_count + other.node_count,
            edges: self.edges.iter().copied().chain(moved).collect(),
            colours: Vec::new(),
        }
    }

    /// Both graphs, each with one more node that is joined to all of its own, and an edge between these two.
    pub(super) fn linked(&self, other: &Graph) -> Graph {
        let both = self.beside(other);
        let (hub, other_hub) = (both.node_count, both.node_count + 1);
        let own = (0..self.node_count).map(|node| (node, hub));
        let of_other = (self.node_count..both.node_count).map(|node| (node, other_hub));
        Graph {
            node_count: both.node_count + 2,
            edges: both.edges.iter().copied().chain(own).chain(of_other).chain([(hub, other_hub)]).collect(),
            colours: Vec::new(),
        }
    }

    /// The number of nodes.
    #[must_use]
    pub const fn node_count(&self) -> usize {
        self.node_count
    }

    /// The two nodes of each edge, the smaller number first.
    #[must_use]
    pub fn edges(&self) -> &[(usize, usize)] {
        &self.edges
    }

    /// The colour of each node in the order of the nodes, or nothing if the graph has no colours.
    #[must_use]
    pub fn colours(&self) -> &[usize] {
        &self.colours
    }
}

/// Brings items into an order that `random` decides (Fisher and Yates, with the generator xorshift).
fn shuffle<T>(items: &mut [T], random: &mut u64) {
    for (last, count) in (1..items.len()).rev().map(|last| (last, last as u64 + 1)) {
        *random ^= *random << 13;
        *random ^= *random >> 7;
        *random ^= *random << 17;
        if let Ok(place) = usize::try_from(*random % count) {
            items.swap(last, place);
        }
    }
}
