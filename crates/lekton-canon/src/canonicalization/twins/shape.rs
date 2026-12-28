//! What the statements of a tree say, whatever its nodes are called.

use crate::{
    budget::Unfinished,
    canonicalization::mentions::{Mentions, Node},
};
use alloc::{collections::BTreeMap, vec::Vec};
use lekton_rdf::{Quad, TermId};

/// A term of a statement of the first node of a tree.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Part {
    /// The first node itself.
    First,
    /// The node that the tree hangs from.
    Parent,
    /// Any other term.
    Term(TermId),
}

/// A tree without the names of its nodes.
#[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Shape {
    /// The statements of the first node that hold no other node of the tree, as subject, predicate, object and graph
    /// name, in order.
    statements: Vec<(Part, TermId, Part, Option<Part>)>,
    /// The shapes of the trees that hang from the first node, in order. Their statements with that node are part of them.
    hanging: Vec<usize>,
}

/// Numbers the shapes of trees of blank nodes. Two trees with the same number can be mapped to each other so that all statements
/// stay, the first node to the first node and the node that one hangs from to that of the other.
pub(super) struct Shapes<'a> {
    /// The statements of each node.
    mentions: &'a Mentions,
    /// The number of each shape.
    numbers: BTreeMap<Shape, usize>,
}

impl<'a> Shapes<'a> {
    /// No shape has a number yet.
    pub(super) const fn new(mentions: &'a Mentions) -> Shapes<'a> {
        Shapes {
            mentions,
            numbers: BTreeMap::new(),
        }
    }

    /// The number of the tree that starts with a node and hangs from `parent`. `hanging` has the nodes that hang from the node in the order
    /// of their numbers, each with its shape.
    ///
    /// Two nodes of one statement are neighbours, so no statement holds two nodes that hang from the node, nor one of them and
    /// the parent.
    pub(super) fn number(&mut self, node: Node, parent: Node, hanging: Vec<(Node, usize)>) -> Result<usize, Unfinished> {
        let first = self.mentions.blank(node)?;
        let parent = self.mentions.blank(parent)?;
        let part = |term: TermId| match term {
            term if term == first => Part::First,
            term if term == parent => Part::Parent,
            term => Part::Term(term),
        };
        let hangs = |term: TermId| {
            let node = term.is_blank().then(|| self.mentions.node(term)).flatten();
            node.is_some_and(|node| hanging.binary_search_by_key(&node, |(node, _)| *node).is_ok())
        };
        let quads = self.mentions.of(node)?.iter().filter(|quad| !quad.terms().any(hangs));
        let write = |quad: &Quad| (part(quad.subject()), quad.predicate(), part(quad.object()), quad.graph().term().map(part));
        let mut statements: Vec<_> = quads.map(write).collect();
        statements.sort_unstable();
        let mut hanging: Vec<usize> = hanging.into_iter().map(|(_, shape)| shape).collect();
        hanging.sort_unstable();
        let next = self.numbers.len();
        Ok(*self.numbers.entry(Shape { statements, hanging }).or_insert(next))
    }
}
