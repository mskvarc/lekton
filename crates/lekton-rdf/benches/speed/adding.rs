//! Adding terms to a dictionary and reading them back.

use crate::pseudorandom::Generator;
use criterion::{Criterion, Throughput};
use lekton_rdf::{Dictionary, TermError, TermId, vocab};

/// The number of terms.
const COUNT: u32 = 100_000;

/// Adds new terms, adds known ones again and resolves ids.
pub(crate) fn bench(criterion: &mut Criterion) -> anyhow::Result<()> {
    let mut random = Generator::new();
    let iris: Vec<String> = (0..COUNT)
        .map(|number| format!("http://example.com/dataset/{:016x}/resource/{number:07}/x", random.next()))
        .collect();
    let texts: Vec<String> = (0..COUNT).map(|number| format!("{number:08}")).collect();
    let mut filled = Dictionary::new();
    let ids = add_iris(&mut filled, &iris)?;

    let mut group = criterion.benchmark_group("adding");
    group.throughput(Throughput::Elements(u64::from(COUNT)));
    group.bench_function("new-iris", |bencher| bencher.iter(|| add_iris(&mut Dictionary::new(), &iris)));
    group.bench_function("known-iris", |bencher| bencher.iter(|| add_iris(&mut filled, &iris)));
    group.bench_function("new-literals", |bencher| bencher.iter(|| add_literals(&mut Dictionary::new(), &texts)));
    group.bench_function("resolve", |bencher| {
        bencher.iter(|| ids.iter().filter(|id| filled.resolve(**id).is_some()).count());
    });
    group.finish();
    Ok(())
}

/// Adds IRIs and returns their ids.
fn add_iris(dictionary: &mut Dictionary, iris: &[String]) -> Result<Vec<TermId>, TermError> {
    iris.iter().map(|iri| dictionary.iri(iri)).collect()
}

/// Adds texts and returns their ids.
fn add_literals(dictionary: &mut Dictionary, texts: &[String]) -> Result<Vec<TermId>, TermError> {
    texts.iter().map(|text| dictionary.literal(text, vocab::xsd::STRING)).collect()
}
