//! Writing terms and documents as canonical N-Quads.

use criterion::{Criterion, Throughput};
use lekton_rdf::{Document, Triple, vocab};
use std::{fmt::Write, hint::black_box};

/// Writes long literals with and without escapes, and a document of 200,000 quads.
pub(crate) fn bench(criterion: &mut Criterion) -> anyhow::Result<()> {
    let mut document = Document::new();
    let literals = [
        (
            "literal-256-KiB-every-second-byte-a-quote",
            document.literal(&"a\"".repeat(131_072), vocab::xsd::STRING)?,
        ),
        ("literal-256-KiB-without-escapes", document.literal(&"ab".repeat(131_072), vocab::xsd::STRING)?),
        (
            "literal-256-KiB-of-lines",
            document.literal(&"a line of 32 bytes for a text. \n".repeat(8_192), vocab::xsd::STRING)?,
        ),
    ];
    let predicate = document.iri("http://example.com/predicate")?;
    for number in 0..200_000 {
        let subject = document.iri(&format!("http://example.com/subject/{}", number / 4))?;
        let object = document.literal(&format!("value number {number}"), vocab::xsd::STRING)?;
        document.insert(Triple::new(subject, predicate, object)?)?;
    }

    let mut text = String::new();
    let mut group = criterion.benchmark_group("writing");
    for (name, literal) in literals {
        group.bench_function(name, |bencher| {
            bencher.iter(|| {
                text.clear();
                write!(text, "{}", black_box(literal).display(document.dictionary()))
            });
        });
    }
    group.sample_size(10);
    group.throughput(Throughput::Elements(document.dataset().len() as u64));
    group.bench_function("document-200000", |bencher| {
        bencher.iter(|| {
            text.clear();
            write!(text, "{document}")
        });
    });
    group.finish();
    Ok(())
}
