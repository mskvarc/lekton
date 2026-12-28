//! Which blank nodes share a statement.

use crate::{
    budget::Unfinished,
    canonicalization::mentions::{Mentions, Node},
    ends::Ends,
};
use alloc::{borrow::ToOwned, collections::BTreeMap, format, string::String, vec::Vec};
use lekton_rdf::{Dictionary, GraphName, Quad, TermId, TermRef};

/// Where a blank node stands in a statement. A predicate is never one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Position {
    /// The subject.
    Subject,
    /// The object.
    Object,
    /// The graph name.
    Graph,
}

/// The number of a relation, which is a position together with the predicate of the statement. All graph names have the same
/// relation, because section 4.7.3 leaves out the predicate there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Relation(usize);

impl Relation {
    /// The number.
    pub(super) const fn index(self) -> usize {
        self.0
    }
}

/// A blank node next to another one.
#[derive(Clone, Copy, Debug)]
pub(super) struct Neighbour {
    /// The neighbour.
    pub(super) node: Node,
    /// How it stands in the statement that both are in.
    pub(super) relation: Relation,
}

/// The neighbours of every blank node, with one entry for each position at which one stands in a statement with the node.
#[derive(Debug)]
pub(super) struct Neighbours {
    /// The neighbours of all nodes, those of one node side by side.
    entries: Vec<Neighbour>,
    /// Where the entries of each node end, which is where those of the next one start.
    ends: Ends,
    /// What the input of the Hash Related Blank Node algorithm starts with for each relation (section 4.7.3, steps 1 and 2).
    relations: Vec<String>,
    /// Whether two of the nodes share a statement of a named graph.
    has_named_graphs: bool,
}

impl Neighbours {
    /// Collects the neighbours of the blank nodes of a dataset.
    pub(super) fn new(mentions: &Mentions, dictionary: &Dictionary) -> Result<Neighbours, Unfinished> {
        let mut neighbours = Neighbours {
            entries: Vec::with_capacity(mentions.len()),
            ends: Ends::with_capacity(mentions.blanks().len()),
            relations: Vec::new(),
            has_named_graphs: false,
        };
        let mut numbers = BTreeMap::new();
        for (node, blank) in Node::all().zip(mentions.blanks()) {
            for quad in mentions.of(node)? {
                for (position, other) in positions(*quad).filter(|(_, term)| term.is_blank() && term != blank) {
                    let predicate = (position != Position::Graph).then(|| quad.predicate());
                    let relation = if let Some(relation) = numbers.get(&(position, predicate)) {
                        *relation
                    } else {
                        let relation = Relation(neighbours.relations.len());
                        neighbours.relations.push(input_start(position, predicate, dictionary)?);
                        numbers.insert((position, predicate), relation);
                        relation
                    };
                    neighbours.entries.push(Neighbour {
                        node: mentions.node(other).ok_or(Unfinished)?,
                        relation,
                    });
                    neighbours.has_named_graphs |= quad.graph() != GraphName::Default;
                }
            }
            neighbours.ends.push(neighbours.entries.len());
        }
        Ok(neighbours)
    }

    /// The number of entries of all nodes together.
    pub(super) const fn len(&self) -> usize {
        self.entries.len()
    }

    /// The neighbours of a node.
    pub(super) fn of(&self, node: Node) -> Result<&[Neighbour], Unfinished> {
        self.ends.range(node.index()).and_then(|range| self.entries.get(range)).ok_or(Unfinished)
    }

    /// What the input of the Hash Related Blank Node algorithm starts with for a relation.
    pub(super) fn input_start(&self, relation: Relation) -> Result<&str, Unfinished> {
        self.relations.get(relation.index()).map(String::as_str).ok_or(Unfinished)
    }

    /// Whether two blank nodes share a statement of a named graph.
    pub(super) const fn has_named_graphs(&self) -> bool {
        self.has_named_graphs
    }
}

/// The letter of a position and the predicate, which is `None` for a graph name (section 4.7.3, steps 1 and 2).
fn input_start(position: Position, predicate: Option<TermId>, dictionary: &Dictionary) -> Result<String, Unfinished> {
    let letter = match position {
        Position::Subject => "s",
        Position::Object => "o",
        Position::Graph => "g",
    };
    let Some(predicate) = predicate else {
        return Ok(letter.to_owned());
    };
    let predicate = dictionary.resolve(predicate).and_then(TermRef::as_iri).ok_or(Unfinished)?;
    Ok(format!("{letter}<{}>", predicate.as_str()))
}

/// The terms of a statement that can be blank nodes.
fn positions(quad: Quad) -> impl Iterator<Item = (Position, TermId)> {
    [
        (Position::Subject, Some(quad.subject())),
        (Position::Object, Some(quad.object())),
        (Position::Graph, quad.graph().term()),
    ]
    .into_iter()
    .filter_map(|(position, term)| Some((position, term?)))
}
