//! Building a document of 30 triples over 60 IRIs.

use anyhow::Context;
use criterion::Criterion;
use lekton_rdf::{Document, Triple};

/// Builds the document, from nothing to its indexes.
pub(crate) fn bench(criterion: &mut Criterion) -> anyhow::Result<()> {
    let iris: Vec<String> = (0..60).map(|number| format!("http://example.com/term/{number}")).collect();
    build(&iris)?;
    criterion.bench_function("small-document/60-iris-30-triples", |bencher| bencher.iter(|| build(&iris)));
    Ok(())
}

/// Adds the IRIs and combines them to triples.
fn build(iris: &[String]) -> anyhow::Result<Document> {
    let mut document = Document::new();
    let ids = iris.iter().map(|iri| document.iri(iri)).collect::<Result<Vec<_>, _>>()?;
    let id = |place: usize| ids.get(place).copied().context("no such term");
    let triples = (0..30).map(|number| Ok(Triple::new(id(number)?, id(number * 7 % 60)?, id(59 - number)?)?));
    let triples = triples.collect::<anyhow::Result<Vec<_>>>()?;
    document.insert_all(triples)?;
    Ok(document)
}
