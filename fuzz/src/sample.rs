//! Documents made of random statements.

use crate::Statement;
use lekton_rdf::{Document, Quad, TermId};

/// A document whose blank nodes are known by their names.
#[derive(Clone, Debug)]
pub struct Sample {
    /// The document.
    pub document: Document,
    /// The names of the blank nodes with their ids, in the order in which they were made.
    nodes: Vec<(u8, TermId)>,
}

impl Sample {
    /// A document with these statements and with a blank node for each of `names`, made in this order. The nodes with a name below
    /// `labelled` have a label.
    pub fn new(statements: impl IntoIterator<Item = Statement>, names: impl IntoIterator<Item = u8>, labelled: u8) -> Option<Sample> {
        let mut document = Document::new();
        let nodes = names.into_iter().map(|name| {
            let node = if name < labelled {
                document.blank(&format!("n{name}"))
            } else {
                document.fresh_blank()
            };
            Some((name, node.ok()?))
        });
        let nodes = nodes.collect::<Option<_>>()?;
        let mut sample = Sample { document, nodes };
        for statement in statements {
            let quad = sample.quad(statement)?;
            sample.document.insert(quad).ok()?;
        }
        Some(sample)
    }

    /// The blank node with a name.
    #[must_use]
    pub fn node(&self, name: u8) -> Option<TermId> {
        self.nodes.iter().find_map(|(known, node)| (*known == name).then_some(*node))
    }

    /// The name of a blank node.
    #[must_use]
    pub fn name(&self, node: TermId) -> Option<u8> {
        self.nodes.iter().find_map(|(name, known)| (*known == node).then_some(*name))
    }

    /// A statement in the terms of the document.
    pub fn quad(&mut self, statement: Statement) -> Option<Quad> {
        let nodes = &self.nodes;
        statement.quad(&mut self.document, |name| {
            nodes.iter().find_map(|(known, node)| (*known == name).then_some(*node))
        })
    }
}
