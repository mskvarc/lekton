//! Canonicalizing small entities, a large dataset and nodes that look alike.

use criterion::{Criterion, Throughput};
use lekton_canon::canonicalize;
use std::fmt::Write;

/// Canonicalizes each dataset, which is parsed beforehand.
fn main() -> anyhow::Result<()> {
    let mut criterion = Criterion::default().configure_from_args();
    let datasets = [
        ("entity-33-quads", entities(1)?),
        ("1000-entities", entities(1_000)?),
        ("ring-of-12", ring(12)?),
        ("100-pairs", pairs(100)?),
    ];
    let mut group = criterion.benchmark_group("canonicalizing");
    for (name, text) in datasets {
        let document = lekton_nquads::parse(&text)?;
        canonicalize(&document)?;
        group.throughput(Throughput::Elements(document.dataset().len() as u64));
        group.bench_function(name, |bencher| bencher.iter(|| canonicalize(&document)));
    }
    group.finish();
    criterion.final_summary();
    Ok(())
}

/// Entities with eight attributes each, where an attribute is a blank node with a type, a value and a time.
fn entities(count: u32) -> anyhow::Result<String> {
    let mut text = String::new();
    for entity in 1..=count {
        let subject = format!("<urn:ngsi-ld:Room:{entity}>");
        writeln!(
            text,
            "{subject} <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://uri.etsi.org/ngsi-ld/default-context/Room> ."
        )?;
        for number in 0..8 {
            let attribute = format!("_:e{entity}a{number}");
            writeln!(text, "{subject} <https://uri.etsi.org/ngsi-ld/default-context/attribute{number}> {attribute} .")?;
            writeln!(
                text,
                "{attribute} <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://uri.etsi.org/ngsi-ld/Property> ."
            )?;
            writeln!(
                text,
                "{attribute} <https://uri.etsi.org/ngsi-ld/hasValue> \"{number}\"^^<http://www.w3.org/2001/XMLSchema#integer> ."
            )?;
            writeln!(
                text,
                "{attribute} <https://uri.etsi.org/ngsi-ld/observedAt> \"2026-12-24T00:00:0{number}Z\"^^<https://uri.etsi.org/ngsi-ld/DateTime> ."
            )?;
        }
    }
    Ok(text)
}

/// Blank nodes in a ring, which all look alike.
fn ring(length: u32) -> anyhow::Result<String> {
    let mut text = String::new();
    for node in 0..length {
        writeln!(text, "_:n{node} <http://example.com/next> _:n{} .", (node + 1) % length)?;
    }
    Ok(text)
}

/// Pairs of blank nodes that point at each other, which all look alike.
fn pairs(count: u32) -> anyhow::Result<String> {
    let mut text = String::new();
    for pair in 0..count {
        writeln!(
            text,
            "_:a{pair} <http://example.com/other> _:b{pair} .\n_:b{pair} <http://example.com/other> _:a{pair} ."
        )?;
    }
    Ok(text)
}
