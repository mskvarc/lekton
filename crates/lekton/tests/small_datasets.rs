//! Isomorphism and canonicalization on every small dataset, against a look at every order of the nodes.
//!
//! A build with optimizations takes larger datasets than one without.
#![cfg(all(feature = "canon", feature = "nquads"))]

use anyhow::ensure;
use lekton::{
    canon,
    nquads::{ParseError, parse},
    rdf::{Document, iso},
};
use lekton_oracles::{parallel, small_datasets::Family};
use std::collections::{BTreeMap, BTreeSet};

/// The document of a dataset.
fn document(family: &Family, dataset: u64) -> Result<Document, ParseError> {
    parse(&family.text(dataset))
}

/// Checks every dataset of a family of at most `most` parts, of which `classes` differ in more than their labels.
fn check(family: &Family, most: usize, classes: usize) -> anyhow::Result<()> {
    let members: Vec<u64> = family.members(most).collect();
    let results = parallel::map(&members, 8, |dataset| {
        let representative = family.representative(*dataset);
        let read = document(family, *dataset)?;
        ensure!(
            iso::isomorphic(&read, &document(family, representative)?)?,
            "a copy of this is told apart:\n{read}"
        );
        Ok((representative, canon::canonicalize(&read)?.into_string()))
    });
    let mut forms: BTreeMap<u64, String> = BTreeMap::new();
    for (dataset, result) in members.iter().zip(results) {
        let (representative, form) = result?;
        assert_eq!(*forms.entry(representative).or_insert_with(|| form.clone()), form, "{}", family.text(*dataset));
    }
    assert_eq!(forms.len(), classes);
    assert_eq!(forms.values().collect::<BTreeSet<_>>().len(), classes, "two datasets have one form");
    check_distinct(family, forms.into_keys())
}

/// Checks that no two of the datasets are isomorphic. Two of different size are not compared.
fn check_distinct(family: &Family, datasets: impl Iterator<Item = u64>) -> anyhow::Result<()> {
    let mut sizes: BTreeMap<u32, Vec<Document>> = BTreeMap::new();
    for dataset in datasets {
        sizes.entry(Family::size(dataset)).or_default().push(document(family, dataset)?);
    }
    for documents in sizes.values() {
        let numbered: Vec<(usize, &Document)> = documents.iter().enumerate().collect();
        let results = parallel::map(&numbered, 8, |(number, one)| {
            for other in documents.iter().skip(number + 1) {
                ensure!(!iso::isomorphic(*one, other)?, "these are not told apart:\n{one}and\n{other}");
            }
            Ok(())
        });
        results.into_iter().collect::<anyhow::Result<()>>()?;
    }
    Ok(())
}

#[test]
fn every_graph_between_a_few_nodes_is_told_from_the_others() -> anyhow::Result<()> {
    // The numbers are those of the sequence A000595 of the On-Line Encyclopedia of Integer Sequences.
    for (nodes, classes) in [(1, 2), (2, 10), (3, 104), (4, 3_044)] {
        if nodes < 4 || !cfg!(debug_assertions) {
            check(&Family::relations(nodes), nodes * nodes, classes)?;
        }
    }
    Ok(())
}

#[test]
fn every_undirected_graph_between_a_few_nodes_is_told_from_the_others() -> anyhow::Result<()> {
    // The numbers are those of the sequence A000088.
    for (nodes, classes) in [(3, 4), (4, 11), (5, 34), (6, 156)] {
        if nodes < 6 || !cfg!(debug_assertions) {
            check(&Family::undirected(nodes), 15, classes)?;
        }
    }
    Ok(())
}

#[test]
fn every_dataset_between_a_few_nodes_is_told_from_the_others() -> anyhow::Result<()> {
    let family = Family::datasets(3);
    let most = if cfg!(debug_assertions) { 3 } else { 4 };
    let classes: BTreeSet<u64> = family.members(most).map(|dataset| family.representative(dataset)).collect();
    check(&family, most, classes.len())
}
