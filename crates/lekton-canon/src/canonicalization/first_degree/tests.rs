//! The Hash First Degree Quads algorithm.

use crate::{
    HashAlgorithm,
    budget::Budget,
    canonicalization::{first_degree::FirstDegree, mentions::Mentions},
};
use alloc::string::{String, ToString};

/// The hash of the statements about the blank node that has a label in a text.
fn hash(text: &str, label: &str) -> String {
    let document = lekton_nquads::parse(text).unwrap();
    let blank = document.blank_scope().get(label).unwrap();
    let mentions = Mentions::new(document.dataset());
    let first_degree = FirstDegree::new(&mentions, document.dictionary(), HashAlgorithm::Sha256, &mut Budget::new(1_000)).unwrap();
    first_degree.digest(mentions.node(blank).unwrap()).unwrap().to_string()
}

/// RDFC-1.0 section 4.6.2, example 4.
#[test]
fn unique_hashes_of_the_standard() {
    let text = "<http://example.com/#p> <http://example.com/#q> _:e0 .\n\
                <http://example.com/#p> <http://example.com/#r> _:e1 .\n\
                _:e0 <http://example.com/#s> <http://example.com/#u> .\n\
                _:e1 <http://example.com/#t> <http://example.com/#u> .\n";
    assert_eq!(hash(text, "e0"), "21d1dd5ba21f3dee9d76c0c00c260fa6f5d5d65315099e553026f4828d0dc77a");
    assert_eq!(hash(text, "e1"), "6fa0b9bdb376852b5743ff39ca4cbf7ea14d34966b2828478fbf222e7c764473");
}

/// RDFC-1.0 section 4.6.2, example 5.
#[test]
fn shared_hashes_of_the_standard() {
    let text = "<http://example.com/#p> <http://example.com/#q> _:e0 .\n\
                <http://example.com/#p> <http://example.com/#q> _:e1 .\n\
                _:e0 <http://example.com/#p> _:e2 .\n\
                _:e1 <http://example.com/#p> _:e3 .\n\
                _:e2 <http://example.com/#r> _:e3 .\n";
    for (label, expected) in [
        ("e0", "3b26142829b8887d011d779079a243bd61ab53c3990d550320a17b59ade6ba36"),
        ("e1", "3b26142829b8887d011d779079a243bd61ab53c3990d550320a17b59ade6ba36"),
        ("e2", "15973d39de079913dac841ac4fa8c4781c0febfba5e83e5c6e250869587f8659"),
        ("e3", "7e790a99273eed1dc57e43205d37ce232252c85b26ca4a6ff74ff3b5aea7bccd"),
    ] {
        assert_eq!(hash(text, label), expected, "{label}");
    }
}

/// A blank node has a set of statements (RDFC-1.0 section 4.4.3, step 2.1).
#[test]
fn a_statement_that_holds_the_node_twice_counts_once() {
    // The output of `printf '_:a <http://example.com/#p> _:a .\n' | shasum -a 256`.
    let expected = "da3be2ae7899464f6c34186a7c5707e09434b21389cdc0d79b0133b45279065c";
    assert_eq!(hash("_:e0 <http://example.com/#p> _:e0 .", "e0"), expected);
}
