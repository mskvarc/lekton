//! Compares a dataset with a copy of it whose blank nodes have other names and another order, which has to be isomorphic. After
//! one change to the copy, the answer has to be the one that trying every mapping gives.
#![no_main]

use lekton_fuzz::{Sample, Statement};
use lekton_rdf::iso::Options;
use libfuzzer_sys::fuzz_target;
use std::{collections::BTreeSet, mem::swap};

/// The number of blank nodes that a dataset can have.
const NODES: u8 = 12;

/// The largest number of blank nodes for which every mapping is tried.
const TRIED: usize = 6;

/// The steps for one comparison, which are spent within milliseconds.
const STEPS: u64 = 50_000;

fuzz_target!(|bytes: &[u8]| {
    let Some(((key, change), rest)) = bytes.split_first_chunk::<{ NODES as usize }>().and_then(|(key, rest)| {
        let (change, rest) = rest.split_first_chunk::<4>()?;
        Some(((key, *change), rest))
    }) else {
        return;
    };
    let [count, change @ ..] = change;
    let nodes = 1 + count % NODES;
    let read = |bytes: &[u8; 3]| Statement::read(*bytes, nodes);
    let first: BTreeSet<Statement> = rest.as_chunks().0.iter().take(64).map(read).collect();
    let names = shuffled(key);
    let second: BTreeSet<Statement> = first.iter().map(|statement| rename(*statement, &names)).collect();
    check_copy(&first, &second);

    let mut changed = second;
    changed.pop_first();
    changed.insert(read(&change));
    check_verdict(&first, &changed);
});

/// The names of the blank nodes in the order of the bytes.
fn shuffled(key: &[u8; NODES as usize]) -> Vec<u8> {
    let mut names: Vec<(u8, u8)> = key.iter().copied().zip(0..).collect();
    names.sort_unstable();
    names.into_iter().map(|(_, name)| name).collect()
}

/// The statement in which each blank node has the name that stands at the place of its own.
fn rename(statement: Statement, names: &[u8]) -> Statement {
    statement.rename(|name| names.get(usize::from(name)).copied().unwrap_or(name))
}

/// A document of these statements in which the blank nodes are made in the order of their names.
fn sample(statements: impl IntoIterator<Item = Statement>) -> Option<Sample> {
    Sample::new(statements, 0..NODES, NODES)
}

/// Checks that a relabelled copy is isomorphic, and that the mapping turns the one into the other.
fn check_copy(first: &BTreeSet<Statement>, second: &BTreeSet<Statement>) {
    let (Some(from), Some(to)) = (sample(first.iter().copied()), sample(second.iter().rev().copied())) else {
        return;
    };
    // A comparison that runs out of steps says nothing.
    let Ok(found) = Options::new().budget(STEPS).bijection(&from.document, &to.document) else {
        return;
    };
    assert!(found.is_some(), "a dataset is not isomorphic to its copy");
    let Some(found) = found else { return };
    assert_eq!(found.len(), used(first).len());
    let partner = |name| to.name(found.get(from.node(name)?)?);
    let mapped = first.iter().map(|statement| statement.rename(|name| partner(name).unwrap_or(NODES)));
    assert_eq!(&mapped.collect::<BTreeSet<_>>(), second);
}

/// Compares the answer for two datasets with the plain one, if they are small enough for that.
fn check_verdict(first: &BTreeSet<Statement>, second: &BTreeSet<Statement>) {
    let nodes = used(first);
    if nodes.len() > TRIED {
        return;
    }
    let (Some(from), Some(to)) = (sample(first.iter().copied()), sample(second.iter().copied())) else {
        return;
    };
    if let Ok(answer) = Options::new().budget(STEPS).isomorphic(&from.document, &to.document) {
        assert_eq!(answer, has_mapping(first, second, &nodes));
    }
}

/// The names of the blank nodes that the statements use, in ascending order.
fn used(statements: &BTreeSet<Statement>) -> Vec<u8> {
    let names: BTreeSet<u8> = statements.iter().flat_map(|statement| statement.nodes()).collect();
    names.into_iter().collect()
}

/// Whether some mapping of the blank nodes turns the first dataset into the second. It tries all of them.
fn has_mapping(first: &BTreeSet<Statement>, second: &BTreeSet<Statement>, nodes: &[u8]) -> bool {
    let mut partners = used(second);
    if first.len() != second.len() || nodes.len() != partners.len() {
        return false;
    }
    loop {
        let partner = |name| nodes.iter().zip(&partners).find_map(|(node, partner)| (*node == name).then_some(*partner));
        let mut mapped = first.iter().map(|statement| statement.rename(|name| partner(name).unwrap_or(name)));
        if mapped.all(|statement| second.contains(&statement)) {
            return true;
        }
        if !next_permutation(&mut partners) {
            return false;
        }
    }
}

/// Moves to the next order of the names, or returns false after the last one, which is the descending one.
fn next_permutation(names: &mut [u8]) -> bool {
    let Some(place) = names.windows(2).rposition(|pair| pair.first() < pair.last()) else {
        return false;
    };
    let (head, tail) = names.split_at_mut(place + 1);
    if let Some(last) = head.last_mut()
        && let Some(larger) = tail.iter_mut().rfind(|name| **name > *last)
    {
        swap(last, larger);
    }
    tail.reverse();
    true
}
