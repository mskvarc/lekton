//! Comparing two datasets up to the names of their blank nodes.

use crate::{
    graph_shapes::{Nodes, chain, document, rings},
    pseudorandom::Generator,
};
use criterion::Criterion;
use lekton_rdf::iso;

/// The edges of a graph.
type Edges = Vec<(usize, usize)>;

/// Compares pairs of equal shapes and pairs that differ only as a whole.
pub(crate) fn bench(criterion: &mut Criterion) -> anyhow::Result<()> {
    let pairs: [(&str, Edges, Edges, usize, Nodes); 6] = [
        ("named-chain-8000", chain(8_001), chain(8_001), 8_001, Nodes::Named),
        ("named-chain-100000", chain(100_001), chain(100_001), 100_001, Nodes::Named),
        ("two-rings-of-10-and-one-of-20", rings(10, 2), rings(20, 1), 20, Nodes::Blank),
        ("two-rings-of-50-and-one-of-100", rings(50, 2), rings(100, 1), 100, Nodes::Blank),
        ("blank-chain-100000", chain(100_000), chain(100_000), 100_000, Nodes::Blank),
        ("separate-pairs-50000", rings(2, 50_000), rings(2, 50_000), 100_000, Nodes::Blank),
    ];
    let mut random = Generator::new();
    let mut group = criterion.benchmark_group("comparing");
    group.sample_size(10);
    for (name, first, second, count, nodes) in pairs {
        let first = document(&first, count, nodes, &mut random)?;
        let second = document(&second, count, nodes, &mut random)?;
        group.bench_function(name, |bencher| bencher.iter(|| iso::isomorphic(&first, &second)));
    }
    group.finish();
    Ok(())
}
