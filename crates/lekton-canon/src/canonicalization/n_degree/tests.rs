//! The Hash N-Degree Quads algorithm.

use crate::{
    HashAlgorithm,
    budget::{Budget, Limit},
    canonicalization::{
        first_degree::FirstDegree,
        issuer::Issuer,
        mentions::{Mentions, Node},
        n_degree::NDegreeHashing,
        neighbours::Neighbours,
        ties::Ties,
        twins::Twins,
    },
};
use alloc::{
    borrow::ToOwned,
    collections::BTreeMap,
    string::{String, ToString},
    vec,
    vec::Vec,
};

/// The hash of each node of a text whose first degree hash another node has too, by label, and what the run issued.
///
/// Every node is hashed on its own, when only the nodes with a hash of their own have a canonical identifier. It is hashed
/// again with the hashes that were kept, which has to give the same.
pub(in crate::canonicalization) fn n_degree_hashes(text: &str, algorithm: HashAlgorithm) -> BTreeMap<String, (String, Vec<String>)> {
    let document = lekton_nquads::parse(text).unwrap();
    let mentions = Mentions::new(document.dataset());
    let label = |node: Node| document.blank_scope().label(mentions.blank(node).unwrap()).unwrap().to_owned();
    let mut budget = Budget::new(Limit::Default.steps(mentions.len()));
    let first_degree = FirstDegree::new(&mentions, document.dictionary(), algorithm, &mut budget).unwrap();
    let (unique, shared): (Vec<&Vec<Node>>, Vec<&Vec<Node>>) = first_degree.lists().iter().partition(|list| list.len() == 1);
    let mut canonical = Issuer::new(first_degree.len());
    for node in unique.into_iter().flatten() {
        canonical.issue(*node).unwrap();
    }

    let neighbours = Neighbours::new(&mentions, document.dictionary()).unwrap();
    let twins = Twins::new(&mentions, &neighbours, &canonical).unwrap();
    let ties = Ties::new(document.dictionary(), algorithm, &mentions, &neighbours);
    let mut hashing = NDegreeHashing::new(algorithm, &first_degree, &neighbours, twins, ties, canonical, &mut budget);
    let hash = |node: Node| {
        let digest = hashing.attempt(node).unwrap();
        let issued = hashing.identifiers.temporary.issued().to_vec();
        assert_eq!(hashing.attempt(node).unwrap(), digest);
        assert_eq!(hashing.identifiers.temporary.issued(), issued);
        (label(node), (digest.to_string(), issued.into_iter().map(label).collect()))
    };
    shared.into_iter().flatten().copied().map(hash).collect()
}

/// RDFC-1.0 section 4.4.2, example 3, with the hashes of tables 7 and 8.
#[test]
fn shared_hashes_of_the_standard() {
    let text = "<http://example.com/#p> <http://example.com/#q> _:e0 .\n\
                <http://example.com/#p> <http://example.com/#q> _:e1 .\n\
                _:e0 <http://example.com/#p> _:e2 .\n\
                _:e1 <http://example.com/#p> _:e3 .\n\
                _:e2 <http://example.com/#r> _:e3 .\n";
    let result = |label: &str, hash: &str| (label.to_owned(), (hash.to_owned(), vec![label.to_owned()]));
    let expected = [
        result("e0", "fbc300de5afafd97a4b9ee1e72b57754dcdcb7ebb724789ac6a94a5b82a48d30"),
        result("e1", "2c0b377baf86f6c18fed4b0df6741290066e73c932861749b172d1e5560f5045"),
    ];
    assert_eq!(n_degree_hashes(text, HashAlgorithm::Sha256), expected.into());
}
