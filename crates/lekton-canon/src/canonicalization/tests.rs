//! The algorithm against RDFC-1.0 written out step by step.

mod specification;

use crate::{
    HashAlgorithm,
    Options,
    canonicalization::{
        n_degree::tests::n_degree_hashes,
        tests::specification::{Statement, canonical_forms, n_degree_results},
    },
};
use alloc::{borrow::ToOwned, format, string::String, vec, vec::Vec};
use lekton_nquads::parse;
use proptest::{
    collection,
    option,
    prelude::*,
    sample::{select, subsequence},
};

/// The N-Quads text of some statements.
fn text(statements: &[Statement]) -> String {
    let lines: Vec<String> = statements.iter().map(|statement| statement.line(str::to_owned)).collect();
    lines.concat()
}

/// The canonical form that `lekton` gives.
fn form(statements: &[Statement], algorithm: HashAlgorithm) -> String {
    let options = Options::new().hash_algorithm(algorithm);
    options.canonicalize(&parse(&text(statements)).unwrap()).unwrap().into_string()
}

/// Checks the hash of every node that shares its first degree hash, and which nodes got an identifier on the way.
fn assert_n_degree_results(statements: &[Statement], algorithm: HashAlgorithm) {
    let hashes = n_degree_hashes(&text(statements), algorithm);
    let results = n_degree_results(statements, algorithm);
    assert_eq!(hashes.len(), results.len());
    for (node, results) in results {
        let (hash, issued) = &hashes[node.trim_start_matches("_:")];
        let issued = issued.iter().map(|label| format!("_:{label}")).collect();
        assert!(results.contains(&(hash.clone(), issued)), "{node} in\n{}", text(statements));
    }
}

/// A blank node or, less often, an IRI.
fn node() -> impl Strategy<Value = String> {
    prop_oneof![
        5 => (0..5_u8).prop_map(|number| format!("_:n{number}")),
        1 => Just("<http://example.com/i>".to_owned()),
    ]
}

/// A statement between a few nodes that are often alike.
fn statement() -> impl Strategy<Value = Statement> {
    let predicate = prop_oneof![4 => Just("<http://example.com/p>"), 1 => Just("<http://example.com/q>")];
    let object = prop_oneof![8 => node(), 1 => Just("\"o\"".to_owned())];
    (node(), predicate, object).prop_map(|(subject, predicate, object)| Statement {
        subject,
        predicate: predicate.to_owned(),
        object,
        graph: None,
    })
}

/// A statement that is in a named graph more often than not.
fn statement_of_a_graph() -> impl Strategy<Value = Statement> {
    (statement(), option::weighted(0.7, node())).prop_map(|(statement, graph)| Statement { graph, ..statement })
}

/// The number of nodes in the trees.
const TREE_NODES: usize = 8;

/// The number of nodes on the circles.
const CIRCLE_NODES: usize = 12;

/// Nodes on circles, each of which points to the next one, and a few lines from one node to others.
///
/// A walk around a circle gives more than ten temporary identifiers, and the lines then lead to several nodes that have one.
fn circles_with_spokes() -> impl Strategy<Value = Vec<Statement>> {
    let node = |number: usize| format!("_:n{number}");
    let link = move |one: usize, predicate: &str, other: usize| Statement {
        subject: node(one),
        predicate: predicate.to_owned(),
        object: node(other),
        graph: None,
    };
    // One circle, two or three.
    let length = select(vec![CIRCLE_NODES, CIRCLE_NODES / 2, CIRCLE_NODES / 3]);
    let spokes = subsequence((0..CIRCLE_NODES).collect::<Vec<usize>>(), 0..4);
    (length, spokes).prop_map(move |(length, spokes)| {
        let next = |node: usize| if (node + 1).is_multiple_of(length) { node + 1 - length } else { node + 1 };
        let circles = (0..CIRCLE_NODES).map(|node| link(node, "<http://example.com/p>", next(node)));
        circles
            .chain(spokes.into_iter().map(|other| link(0, "<http://example.com/q>", other)))
            .collect()
    })
}

/// The statements with other names for their nodes, in another order.
fn renamed(statements: &[Statement], names: &[usize]) -> Vec<Statement> {
    let rename = |term: &String| match term.strip_prefix("_:n") {
        Some(number) => format!("_:m{}", names[number.parse::<usize>().unwrap()]),
        None => term.clone(),
    };
    let rename_all = |statement: &Statement| Statement {
        subject: rename(&statement.subject),
        predicate: statement.predicate.clone(),
        object: rename(&statement.object),
        graph: statement.graph.as_ref().map(rename),
    };
    statements.iter().rev().map(rename_all).collect()
}

/// The names of so many nodes in every order.
fn names(count: usize) -> impl Strategy<Value = Vec<usize>> {
    Just((0..count).collect::<Vec<usize>>()).prop_shuffle()
}

/// A hash function.
fn algorithm() -> impl Strategy<Value = HashAlgorithm> {
    select(vec![HashAlgorithm::Sha256, HashAlgorithm::Sha384, HashAlgorithm::Sha512])
}

/// Nodes that point to others with several nodes that hang from them, some of which are alike.
fn trees() -> impl Strategy<Value = Vec<Statement>> {
    let link = |subject: String, object: String, graph: Option<String>| Statement {
        subject,
        predicate: "<http://example.com/p>".to_owned(),
        object,
        graph,
    };
    let parents = collection::vec(0..5_usize, TREE_NODES - 2);
    let values = collection::vec((2..TREE_NODES, 0..2_u8), 0..3);
    let graph = select(vec![None, Some("<http://example.com/g>".to_owned()), Some("_:n0".to_owned())]);
    (parents, values, graph).prop_map(move |(parents, values, graph)| {
        let hanging = (2..TREE_NODES).zip(parents);
        hanging
            .map(|(node, parent)| link(format!("_:n{}", parent % node.min(5)), format!("_:n{node}"), graph.clone()))
            .chain(values.into_iter().map(|(node, value)| link(format!("_:n{node}"), format!("\"{value}\""), None)))
            .collect()
    })
}

/// The settings for so many random datasets.
fn cases(cases: u32) -> ProptestConfig {
    ProptestConfig {
        cases,
        failure_persistence: None,
        ..ProptestConfig::default()
    }
}

proptest! {
    #![proptest_config(cases(4_000))]

    #[test]
    fn a_dataset_without_named_graphs_has_one_form(statements in collection::vec(statement(), 0..9), names in names(5), algorithm in algorithm()) {
        assert_n_degree_results(&statements, algorithm);
        let forms = canonical_forms(&statements, algorithm);
        prop_assert_eq!(forms.len(), 1);
        prop_assert_eq!(Some(&form(&statements, algorithm)), forms.first());
        prop_assert_eq!(Some(&form(&renamed(&statements, &names), algorithm)), forms.first());
    }

    #[test]
    fn a_dataset_with_named_graphs_gets_the_same_of_its_forms_under_all_names(
        statements in collection::vec(statement_of_a_graph(), 0..7),
        names in names(5),
        algorithm in algorithm(),
    ) {
        assert_n_degree_results(&statements, algorithm);
        let form = form(&statements, algorithm);
        prop_assert!(canonical_forms(&statements, algorithm).contains(&form));
        prop_assert_eq!(form, self::form(&renamed(&statements, &names), algorithm));
    }
}

proptest! {
    #![proptest_config(cases(200))]

    #[test]
    fn temporary_identifiers_are_compared_as_texts(statements in circles_with_spokes(), names in names(CIRCLE_NODES), algorithm in algorithm()) {
        assert_n_degree_results(&statements, algorithm);
        let forms = canonical_forms(&statements, algorithm);
        prop_assert_eq!(forms.len(), 1);
        prop_assert_eq!(Some(&form(&statements, algorithm)), forms.first());
        prop_assert_eq!(Some(&form(&renamed(&statements, &names), algorithm)), forms.first());
    }
}

proptest! {
    #![proptest_config(cases(1_000))]

    #[test]
    fn nodes_that_can_change_places_do_not_change_the_form(statements in trees(), names in names(TREE_NODES), algorithm in algorithm()) {
        assert_n_degree_results(&statements, algorithm);
        let form = form(&statements, algorithm);
        prop_assert!(canonical_forms(&statements, algorithm).contains(&form));
        prop_assert_eq!(form, self::form(&renamed(&statements, &names), algorithm));
    }
}
