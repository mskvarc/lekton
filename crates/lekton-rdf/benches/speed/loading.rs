//! Filling a dataset with 200,000 random quads.

use crate::random_dataset::random_quads;
use criterion::Criterion;
use lekton_rdf::{Dataset, Indexes, Quad};

/// Loads the quads in bulk and one at a time.
pub(crate) fn bench(criterion: &mut Criterion) -> anyhow::Result<()> {
    let random = random_quads()?;
    let mut group = criterion.benchmark_group("loading");
    group.sample_size(10);
    for (name, indexes) in [("default", Indexes::default()), ("minimal", Indexes::MINIMAL)] {
        group.bench_function(format!("bulk-{name}"), |bencher| bencher.iter(|| in_bulk(&random.quads, indexes)));
        group.bench_function(format!("single-{name}"), |bencher| bencher.iter(|| one_at_a_time(&random.quads, indexes)));
    }
    group.finish();
    Ok(())
}

/// Adds all quads with one call.
fn in_bulk(quads: &[Quad], indexes: Indexes) -> Dataset {
    let mut dataset = Dataset::with_indexes(indexes);
    dataset.extend(quads.iter().copied());
    dataset
}

/// Adds each quad with a call of its own.
fn one_at_a_time(quads: &[Quad], indexes: Indexes) -> Dataset {
    let mut dataset = Dataset::with_indexes(indexes);
    for quad in quads {
        dataset.insert(*quad);
    }
    dataset
}
