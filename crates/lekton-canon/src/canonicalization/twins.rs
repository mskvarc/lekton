//! Blank nodes that can change places.

mod links;
mod shape;

use crate::{
    budget::Unfinished,
    canonicalization::{
        issuer::Issuer,
        mentions::{Mentions, Node},
        neighbours::Neighbours,
        twins::{
            links::{Hanging, Links},
            shape::Shapes,
        },
    },
};
use alloc::{collections::BTreeMap, vec::Vec};

/// Which nodes can change places, together with everything that hangs from them, so that every statement of the dataset stays.
///
/// A node with only one neighbour hangs from that one. Without it, the neighbour may hang from another node in turn, so whole
/// trees can hang from a node. Two of them that hang from the same node and say the same can change places, and their first nodes
/// are twins. Nodes that are found equal in any other way, such as those on a circle, are not taken for twins.
///
/// Only nodes without a canonical identifier count, as nodes and as neighbours.
#[derive(Debug)]
pub(super) struct Twins {
    /// For each node the first of its twins, itself included.
    firsts: Vec<Node>,
}

impl Twins {
    /// Finds the twins of a dataset. The time grows with the size of the dataset, apart from sorting.
    pub(super) fn new(mentions: &Mentions, neighbours: &Neighbours, canonical: &Issuer) -> Result<Twins, Unfinished> {
        let count = mentions.blanks().len();
        let links = Links::new(neighbours, canonical, count)?;
        let hanging = links.hanging(count)?;

        // The number of the tree that starts with each node, and the first node of those that hang from one node with one number.
        let mut trees = BTreeMap::new();
        let mut first_ones = BTreeMap::new();
        let mut shapes = Shapes::new(mentions);
        for Hanging { node, parent } in &hanging {
            let others = links.of(*node)?.iter().filter(|other| *other != parent);
            let below = others.map(|other| Ok((*other, *trees.get(other).ok_or(Unfinished)?)));
            let shape = shapes.number(*node, *parent, below.collect::<Result<_, Unfinished>>()?)?;
            trees.insert(*node, shape);
            let first = first_ones.entry((*parent, shape)).or_insert(*node);
            *first = (*first).min(*node);
        }

        let mut firsts: Vec<Node> = Node::all().take(count).collect();
        for Hanging { node, parent } in hanging {
            let shape = *trees.get(&node).ok_or(Unfinished)?;
            *firsts.get_mut(node.index()).ok_or(Unfinished)? = *first_ones.get(&(parent, shape)).ok_or(Unfinished)?;
        }
        Ok(Twins { firsts })
    }

    /// The first of the twins of a node, which is the node itself if it has none.
    pub(super) fn first(&self, node: Node) -> Result<Node, Unfinished> {
        self.firsts.get(node.index()).copied().ok_or(Unfinished)
    }
}

#[cfg(test)]
mod tests;
