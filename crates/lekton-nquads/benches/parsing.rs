//! Reading N-Quads with one thread, as statements and as a document.

use criterion::{Criterion, Throughput};
use lekton_nquads::{Options, ParseError, statements};
use lekton_rdf::{Dictionary, Indexes};
use std::fmt::Write;

/// Reads each text into a dictionary, and into a document with few and with the default indexes.
fn main() -> anyhow::Result<()> {
    let mut criterion = Criterion::default().configure_from_args();
    for (name, text) in [("iris", iris()?), ("literals", literals()?), ("blank-nodes", blank_nodes()?)] {
        read_all(&text)?;
        let mut group = criterion.benchmark_group(format!("parsing/{name}"));
        group.throughput(Throughput::Bytes(text.len() as u64));
        group.bench_function("statements", |bencher| bencher.iter(|| read_all(&text)));
        for (indexes_name, indexes) in [("minimal", Indexes::MINIMAL), ("default", Indexes::default())] {
            let options = Options::new().indexes(indexes).max_threads(1);
            group.bench_function(format!("document-{indexes_name}"), |bencher| bencher.iter(|| options.parse(&text)));
        }
        group.finish();
    }
    let short = "<http://example.com/alice> <http://xmlns.com/foaf/0.1/name> \"Alice\" .\n";
    criterion.bench_function("parsing/one-statement", |bencher| bencher.iter(|| lekton_nquads::parse(short)));
    criterion.final_summary();
    Ok(())
}

/// Counts the statements of a text, whose terms go into a dictionary.
fn read_all(text: &str) -> Result<usize, ParseError> {
    let mut dictionary = Dictionary::new();
    let mut read = statements(text, &mut dictionary);
    read.try_fold(0, |count, statement| statement.map(|_| count + 1))
}

/// 20,000 statements between IRIs in 100 named graphs.
fn iris() -> anyhow::Result<String> {
    let mut text = String::new();
    for number in 0..20_000 {
        let (subject, predicate, object, graph) = (number / 5, number % 5, number * 7 % 9_000, number / 200);
        writeln!(
            text,
            "<http://example.com/department/{subject}/person> <http://example.com/vocabulary#relation{predicate}> \
             <http://example.com/publication/{object}> <http://example.com/graph/{graph}> .",
        )?;
    }
    Ok(text)
}

/// 20,000 statements with texts, some of them with an escape, a language tag or a datatype.
fn literals() -> anyhow::Result<String> {
    let mut text = String::new();
    for number in 0..20_000 {
        write!(
            text,
            "<http://example.com/item/{}> <http://example.com/vocabulary#property{}> ",
            number / 4,
            number % 4
        )?;
        match number % 4 {
            0 => writeln!(text, "\"the label of item {number}\"@en .")?,
            1 => writeln!(text, "\"{number}\"^^<http://www.w3.org/2001/XMLSchema#integer> .")?,
            2 => writeln!(text, "\"a longer text with a \\\"quoted\\\" word, which item {number} has\" .")?,
            _ => writeln!(text, "\"value {}\" .", number % 1_000)?,
        }
    }
    Ok(text)
}

/// 20,000 statements around 5,000 blank nodes.
fn blank_nodes() -> anyhow::Result<String> {
    let mut text = String::new();
    for number in 0..5_000 {
        writeln!(
            text,
            "<http://example.com/thing/{}> <http://example.com/hasAttribute> _:b{number} .",
            number / 8
        )?;
        writeln!(
            text,
            "_:b{number} <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <http://example.com/Property> ."
        )?;
        writeln!(
            text,
            "_:b{number} <http://example.com/hasValue> \"{number}\"^^<http://www.w3.org/2001/XMLSchema#integer> ."
        )?;
        writeln!(text, "_:b{number} <http://example.com/partOf> _:b{} .", number / 2)?;
    }
    Ok(text)
}
