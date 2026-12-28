//! Which nodes share a statement, and which of them hang from another one.

use crate::{
    budget::Unfinished,
    canonicalization::{issuer::Issuer, mentions::Node, neighbours::Neighbours},
    ends::Ends,
};
use alloc::{collections::VecDeque, vec, vec::Vec};

/// The nodes that share a statement with each node, each once. Nodes with a canonical identifier have none and are none.
pub(super) struct Links {
    /// The nodes next to all nodes, those of one node side by side.
    nodes: Vec<Node>,
    /// Where those of each node end.
    ends: Ends,
}

/// A node that hangs from another one, which is then the only way from it and from what hangs from it to the other nodes.
#[derive(Clone, Copy)]
pub(super) struct Hanging {
    /// The node.
    pub(super) node: Node,
    /// The node that it hangs from.
    pub(super) parent: Node,
}

impl Links {
    /// The nodes next to those without a canonical identifier.
    pub(super) fn new(neighbours: &Neighbours, canonical: &Issuer, node_count: usize) -> Result<Links, Unfinished> {
        let mut links = Links {
            nodes: Vec::with_capacity(neighbours.len()),
            ends: Ends::with_capacity(node_count),
        };
        let mut found = Vec::new();
        for node in Node::all().take(node_count) {
            if canonical.number(node).is_none() {
                let others = neighbours.of(node)?.iter().map(|neighbour| neighbour.node);
                found.extend(others.filter(|other| canonical.number(*other).is_none()));
                found.sort_unstable();
                found.dedup();
                links.nodes.append(&mut found);
            }
            links.ends.push(links.nodes.len());
        }
        Ok(links)
    }

    /// The nodes next to one, in the order of their numbers.
    pub(super) fn of(&self, node: Node) -> Result<&[Node], Unfinished> {
        self.ends.range(node.index()).and_then(|range| self.nodes.get(range)).ok_or(Unfinished)
    }

    /// Takes away the nodes with one neighbour until there are none, and returns them in this order. Each therefore comes after
    /// those that hang from it. What is left are the circles and what connects them, or one node of a tree.
    ///
    /// The nodes that had one neighbour first are taken first, so a tree gets smaller from all sides and its centre is left. Equal
    /// trees around a node then all hang from it. In another order that node could hang from one of them.
    pub(super) fn hanging(&self, node_count: usize) -> Result<Vec<Hanging>, Unfinished> {
        let mut parents: Vec<Option<Node>> = vec![None; node_count];
        let mut open = Vec::with_capacity(node_count);
        for node in Node::all().take(node_count) {
            open.push(self.of(node)?.len());
        }
        let mut ready: VecDeque<Node> = Node::all().zip(&open).filter(|(_, open)| **open == 1).map(|(node, _)| node).collect();
        let mut hanging = Vec::with_capacity(ready.len());
        while let Some(node) = ready.pop_front() {
            let hangs_from_node = |other: &Node| parents.get(other.index()) == Some(&Some(node));
            // The last node of a tree has no neighbour left, because all of them hang from it.
            let Some(parent) = self.of(node)?.iter().copied().find(|other| !hangs_from_node(other)) else {
                continue;
            };
            *parents.get_mut(node.index()).ok_or(Unfinished)? = Some(parent);
            hanging.push(Hanging { node, parent });
            let open = open.get_mut(parent.index()).ok_or(Unfinished)?;
            *open = open.checked_sub(1).ok_or(Unfinished)?;
            if *open == 1 {
                ready.push_back(parent);
            }
        }
        Ok(hanging)
    }
}
