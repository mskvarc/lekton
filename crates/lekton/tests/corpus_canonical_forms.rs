//! The canonical forms of small datasets of real data, which `tests/corpus/fetch.sh` brings, against another implementation.
#![cfg(all(feature = "canon", feature = "nquads"))]

use anyhow::Context;
use lekton::{canon, nquads::parse, rdf::iso};
use lekton_oracles::{
    corpus::{files, source, text},
    grammar::{Format, Grammar, Object, Statement},
    messages::{messages, pages},
    parallel,
    relabelling::scrambled,
};
use rdf_canon_model::{BlankNode, GraphName, Literal, NamedNode, NamedOrBlankNode, Quad, Term};

/// The streams of messages, each of which is a small graph or dataset.
const STREAMS: [&str; 11] = [
    "river-assist-iot-weather-graphs",
    "river-citypulse-traffic-graphs",
    "river-digital-agenda-indicators",
    "river-linked-spending",
    "river-lod-katrina",
    "river-muziekweb",
    "river-nanopubs",
    "river-officegraph",
    "river-openaire-lod",
    "river-osm2rdf-denmark",
    "river-politiquices",
];

/// The data that was found in web pages, in which each page has a graph of its own.
const WEB: [&str; 3] = ["web-lakes", "web-mountains", "web-rivers"];

/// The most lines of a dataset that is compared.
const LINES: usize = 400;

/// The messages that are taken from each stream.
const MESSAGES: usize = 1_500;

/// An IRI or a blank node of the other implementation.
fn node(term: &Object) -> anyhow::Result<NamedOrBlankNode> {
    match term {
        Object::Iri(iri) => Ok(NamedNode::new(iri)?.into()),
        Object::Blank(label) => Ok(BlankNode::new(label)?.into()),
        Object::Literal { .. } => anyhow::bail!("a literal is no node"),
    }
}

/// An object of the other implementation.
fn object(term: &Object) -> anyhow::Result<Term> {
    let Object::Literal { lexical, datatype, tag } = term else {
        return Ok(node(term)?.into());
    };
    Ok(match (datatype, tag) {
        (Some(datatype), _) => Literal::new_typed_literal(lexical, NamedNode::new(datatype)?),
        (None, Some(tag)) => Literal::new_language_tagged_literal(lexical, tag)?,
        (None, None) => Literal::new_simple_literal(lexical),
    }
    .into())
}

/// A quad of the other implementation.
fn quad(statement: &Statement) -> anyhow::Result<Quad> {
    let Statement::Terms(terms) = statement else {
        anyhow::bail!("an escape names no character")
    };
    let [subject, predicate, value, graph @ ..] = terms.as_slice() else {
        anyhow::bail!("a statement has at least three terms")
    };
    let Object::Iri(predicate) = predicate else {
        anyhow::bail!("a predicate is an IRI")
    };
    let graph = match graph.first() {
        Some(name) => match node(name)? {
            NamedOrBlankNode::NamedNode(name) => name.into(),
            NamedOrBlankNode::BlankNode(name) => name.into(),
        },
        None => GraphName::DefaultGraph,
    };
    Ok(Quad::new(node(subject)?, NamedNode::new(predicate)?, object(value)?, graph))
}

/// What a check says about a dataset that the other implementation gives another form.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Comparison {
    /// The forms are the same.
    Same,
    /// The forms differ. This is the hash of the one that `lekton` gives.
    Different(String),
}

/// The hashes of the datasets for which the other implementation gives another form.
///
/// It takes the temporary identifier `b10` for an earlier one than `b2`, where RDFC-1.0 section 4.8.3, step 5.3.1, asks for the order in
/// which they were issued. An implementation in another language, which `tests/oracles/languages/make-hashes.sh` installs, gives these hashes too.
const DIFFERENT: [&str; 2] = [
    "ebf95460e032b83cebbb9fa4f11bc49b20813debb52a85a3a0d2fc1fad1ce0fd",
    "bb7d172a18d7975f02068e7e5e34c1fcdba83efd1e1de4c7644df511a29d1228",
];

/// Compares the canonical form of a dataset with those of a copy and of the other implementation.
fn check(grammar: &Grammar, text: &str) -> anyhow::Result<Comparison> {
    let document = parse(text)?;
    let canonical = canon::canonicalize(&document)?;
    let copy = parse(&scrambled(&document))?;
    anyhow::ensure!(canon::canonicalize(&copy)?.as_str() == canonical.as_str(), "a copy has another canonical form");
    anyhow::ensure!(iso::isomorphic(&document, &copy)?, "a copy is not isomorphic");
    anyhow::ensure!(
        iso::isomorphic(&document, &parse(canonical.as_str())?)?,
        "the canonical form is another dataset"
    );
    let quads = grammar.statements(text)?.iter().map(quad).collect::<anyhow::Result<Vec<Quad>>>()?;
    if rdf_canon::canonicalize_quads(&quads)? == canonical.as_str() {
        Ok(Comparison::Same)
    } else {
        Ok(Comparison::Different(canonical.hash().to_string()))
    }
}

#[test]
fn small_datasets_of_real_data_have_the_form_that_the_reference_gives() -> anyhow::Result<()> {
    let grammar = Grammar::read(Format::NQuads)?;
    let mut datasets: Vec<String> = Vec::new();
    for name in STREAMS.into_iter().chain(WEB) {
        let Some(folder) = source(name) else { return Ok(()) };
        for path in files(&folder, &[".gz"])? {
            let text = text(&path)?;
            let is_small = |dataset: &&str| dataset.lines().count() <= LINES;
            if WEB.contains(&name) {
                datasets.extend(pages(&text).filter(is_small).map(str::to_owned));
            } else {
                datasets.extend(messages(&text).filter(is_small).take(MESSAGES).map(str::to_owned));
            }
        }
    }
    let results = parallel::map(&datasets, 8, |dataset| check(&grammar, dataset).with_context(|| dataset.clone()));
    let results = results.into_iter().collect::<anyhow::Result<Vec<Comparison>>>()?;
    let same = results.iter().filter(|result| **result == Comparison::Same).count();
    let different: Vec<&Comparison> = results.iter().filter(|result| **result != Comparison::Same).collect();
    assert_eq!(
        different,
        DIFFERENT.map(|hash| Comparison::Different(hash.to_owned())).iter().collect::<Vec<_>>()
    );
    assert_eq!(same, 29_840);
    Ok(())
}
