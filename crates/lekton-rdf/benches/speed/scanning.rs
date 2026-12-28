//! Finding quads in a dataset of 200,000 random ones.

use crate::random_dataset::random_quads;
use criterion::{Criterion, Throughput};
use lekton_rdf::{Dataset, Pattern};

/// Finds the first match of a pattern, one quad and all quads.
pub(crate) fn bench(criterion: &mut Criterion) -> anyhow::Result<()> {
    let random = random_quads()?;
    let dataset: Dataset = random.quads.iter().copied().collect();

    let mut group = criterion.benchmark_group("scanning");
    group.bench_function("first-of-predicate", |bencher| {
        let mut predicates = random.predicates.iter().cycle();
        bencher.iter(|| predicates.next().and_then(|predicate| dataset.scan(Pattern::ANY.predicate(*predicate)).next()));
    });
    group.bench_function("first-of-subject", |bencher| {
        let mut subjects = random.subjects.iter().cycle();
        bencher.iter(|| subjects.next().and_then(|subject| dataset.scan(Pattern::ANY.subject(*subject)).next()));
    });
    group.bench_function("contains", |bencher| {
        let mut quads = random.quads.iter().cycle();
        bencher.iter(|| quads.next().is_some_and(|quad| dataset.contains(*quad)));
    });
    group.throughput(Throughput::Elements(dataset.len() as u64));
    group.bench_function("every-quad", |bencher| {
        bencher.iter(|| dataset.iter().filter(|quad| quad.object().is_literal()).count());
    });
    group.finish();
    Ok(())
}
