//! Datasets of a known shape, whose nodes and statements stand in a random order.

use crate::pseudorandom::Generator;
use anyhow::Context;
use lekton_rdf::{Document, TermId, Triple};

/// What the nodes of a shape are.
#[derive(Clone, Copy)]
pub(crate) enum Nodes {
    /// IRIs.
    Named,
    /// Blank nodes.
    Blank,
}

/// The edges of `count` separate rings with `length` nodes each.
pub(crate) fn rings(length: usize, count: usize) -> Vec<(usize, usize)> {
    let ring = |start: usize| (0..length).map(move |node| (start + node, start + (node + 1) % length));
    (0..count).flat_map(|number| ring(number * length)).collect()
}

/// The edges of a chain with `length` nodes.
pub(crate) fn chain(length: usize) -> Vec<(usize, usize)> {
    (1..length).map(|node| (node - 1, node)).collect()
}

/// A document with one triple for each edge between `count` nodes.
pub(crate) fn document(edges: &[(usize, usize)], count: usize, nodes: Nodes, random: &mut Generator) -> anyhow::Result<Document> {
    let mut document = Document::new();
    let predicate = document.iri("http://example.com/predicate")?;
    let mut order: Vec<usize> = (0..count).collect();
    random.shuffle(&mut order);
    let mut placed: Vec<(usize, TermId)> = Vec::with_capacity(count);
    for node in order {
        let term = match nodes {
            Nodes::Named => document.iri(&format!("http://example.com/node/{node}"))?,
            Nodes::Blank => document.fresh_blank()?,
        };
        placed.push((node, term));
    }
    placed.sort_unstable();
    let term = |node: usize| placed.get(node).map(|(_, term)| *term).context("an edge to a node that does not exist");
    let mut triples = edges
        .iter()
        .map(|(from, to)| Ok(Triple::new(term(*from)?, predicate, term(*to)?)?))
        .collect::<anyhow::Result<Vec<_>>>()?;
    random.shuffle(&mut triples);
    document.insert_all(triples)?;
    Ok(document)
}
