//! Which permutations are tried, and which path is chosen.

use crate::{
    HashAlgorithm,
    budget::{Budget, Unfinished},
    canonicalization::{
        issuer::{Identifiers, Issuer},
        mentions::{Mentions, Node},
        n_degree::{
            choice::{Choice, Outcome},
            permutation::next_permutation,
        },
        neighbours::Neighbours,
        ties::Ties,
    },
    digest::{Digest, Hasher},
};
use alloc::{
    collections::BTreeSet,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt::Write;
use lekton_rdf::{Dataset, Dictionary};
use proptest::{collection::vec, prelude::*};

/// The number of nodes.
const NODES: usize = 16;

/// Identifiers for the first nodes, canonical ones and then temporary ones.
fn identifiers(canonical_count: usize, temporary_count: usize) -> Identifiers {
    let mut identifiers = Identifiers {
        canonical: Issuer::new(NODES),
        temporary: Issuer::new(NODES),
    };
    for node in Node::all().take(canonical_count) {
        identifiers.canonical.issue(node).unwrap();
    }
    for node in Node::all().skip(canonical_count).take(temporary_count) {
        identifiers.temporary.issue(node).unwrap();
    }
    identifiers
}

/// Nodes that cannot change places with any other one.
fn alone(list: Vec<Node>) -> impl ExactSizeIterator<Item = (Node, Node)> {
    list.into_iter().map(|node| (node, node))
}

/// The path of a permutation after step 5.4.4 of section 4.8.3, and the nodes that got an identifier.
fn path(permutation: &[Node], canonical_count: usize, temporary_count: usize) -> (String, Vec<Node>) {
    let mut identifiers = identifiers(canonical_count, temporary_count);
    let mut path = String::new();
    for node in permutation {
        if identifiers.canonical.number(*node).is_none() {
            identifiers.temporary.issue(*node).unwrap();
        }
        write!(path, "{}", identifiers.of(*node).unwrap()).unwrap();
    }
    (path, identifiers.temporary.issued().iter().skip(temporary_count).copied().collect())
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 300, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn merging_gives_the_least_path_of_all_permutations(
        canonical_count in 0..3_usize,
        temporary_count in 6..11_usize,
        places in vec(0..NODES, 1..7),
    ) {
        let mut list: Vec<Node> = Node::all().take(NODES).filter(|node| places.contains(&node.index())).collect();
        list.extend(places.iter().filter_map(|place| Node::all().nth(*place)).take(2));
        list.sort_unstable();

        let mut permutation = list.clone();
        let mut paths = BTreeSet::new();
        loop {
            let (path, issued) = path(&permutation, canonical_count, temporary_count);
            // The nodes get their identifiers in the order of their numbers in the first attempt.
            if issued.is_sorted() {
                paths.insert(path);
            }
            if !next_permutation(&mut permutation) {
                break;
            }
        }

        let mut identifiers = identifiers(canonical_count, temporary_count);
        let mut budget = Budget::new(u64::MAX);
        let choice = Choice::new(alone(list), &mut identifiers, &mut budget).unwrap();
        prop_assert_eq!(Some(choice.path.into_text()), paths.pop_first().map(String::into_bytes));
    }
}

/// The hash of a text.
fn digest(text: &str) -> Digest {
    let mut hasher = Hasher::new(HashAlgorithm::Sha256);
    hasher.update(text);
    hasher.finish()
}

/// Gives a choice a hash for each node that it reaches, until it has a path.
fn finish(mut choice: Choice, hashes: &[u8], identifiers: &mut Identifiers, budget: &mut Budget) -> String {
    let dictionary = Dictionary::new();
    let mentions = Mentions::new(&Dataset::new());
    let neighbours = Neighbours::new(&mentions, &dictionary).unwrap();
    let ties = Ties::new(&dictionary, HashAlgorithm::Sha256, &mentions, &neighbours);
    loop {
        match choice.advance(identifiers, &ties, budget).unwrap() {
            Outcome::Reached(node) => choice.append(digest(&hashes[node.index()].to_string())),
            Outcome::Chosen(path) => return String::from_utf8(path).unwrap(),
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 300, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn the_least_path_is_chosen_with_the_identifiers_of_its_order(hashes in vec(0..4_u8, 1..6)) {
        // The path after steps 5.4.4 and 5.4.5 of section 4.8.3, where the nodes get their identifiers in this order.
        let path = |order: &[Node]| {
            let mut path = String::new();
            for number in 0..order.len() {
                write!(path, "_:b{number}").unwrap();
            }
            for (number, node) in order.iter().enumerate() {
                write!(path, "_:b{number}<{}>", digest(&hashes[node.index()].to_string())).unwrap();
            }
            path
        };
        let list: Vec<Node> = Node::all().take(hashes.len()).collect();
        let mut order = list.clone();
        let mut least = path(&order);
        while next_permutation(&mut order) {
            least = least.min(path(&order));
        }

        let mut identifiers = identifiers(0, 0);
        let mut budget = Budget::new(u64::MAX);
        let choice = Choice::new(alone(list), &mut identifiers, &mut budget).unwrap();
        let chosen = finish(choice, &hashes, &mut identifiers, &mut budget);
        prop_assert_eq!(&chosen, &least);
        let issued = identifiers.temporary.issued().to_vec();
        prop_assert_eq!(path(&issued), chosen);
    }
}

#[test]
fn each_node_of_an_order_takes_a_step() {
    for (steps, expected) in [(9, Some(Unfinished)), (10, None)] {
        let mut identifiers = identifiers(2, 7);
        let mut budget = Budget::new(steps);
        let choice = Choice::new(alone(Node::all().take(10).collect()), &mut identifiers, &mut budget);
        assert_eq!(choice.err(), expected);
    }
}

#[test]
fn nodes_that_can_change_places_are_tried_in_one_order() {
    // The first two nodes can change places, and so can the other three. Ten ways to mix them are left of 120 orders.
    let nodes: Vec<Node> = Node::all().take(5).collect();
    let list = nodes.iter().map(|node| (nodes[if node.index() < 2 { 0 } else { 2 }], *node));
    let mut identifiers = identifiers(0, 0);
    let mut budget = Budget::new(1_000);
    let choice = Choice::new(list, &mut identifiers, &mut budget).unwrap();
    let mut order = choice.order;
    let mut count = 1;
    while next_permutation(&mut order) {
        count += 1;
    }
    assert_eq!(count, 10);
}
