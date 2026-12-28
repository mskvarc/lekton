//! Isomorphism in `lekton-rdf`, held to verdicts that do not come from it.
#![cfg(feature = "nquads")]

use anyhow::Context;
use lekton::{
    nquads::parse,
    rdf::{Document, Triple, iso, iso::IsoErrorKind, vocab::rdf},
};
use lekton_oracles::{
    isomorphism::{Verdict, pairs},
    look_alikes::{Graph, LookAlikes, frucht, look_alikes, rook, shrikhande},
};
use proptest::{bool::weighted, collection::vec, option, prelude::*};
use rdf_canon_model::{BlankNode, GraphName as ModelGraphName, NamedNode, Quad as ModelQuad};
use std::fs;

/// The document of a graph, in an order that `seed` decides.
fn document(graph: &Graph, seed: u64) -> anyhow::Result<Document> {
    Ok(graph.document(seed)?.0)
}

#[test]
fn every_pair_of_documents_gets_its_verdict() -> anyhow::Result<()> {
    let pairs = pairs()?;
    assert_eq!(pairs.len(), 431);
    for pair in pairs {
        let (left, right) = (parse(&fs::read_to_string(&pair.left)?)?, parse(&fs::read_to_string(&pair.right)?)?);
        let expected = pair.verdict == Verdict::Isomorphic;
        assert_eq!(iso::isomorphic(&left, &right)?, expected, "{}", pair.name);
        assert_eq!(iso::isomorphic(&right, &left)?, expected, "{}", pair.name);
    }
    Ok(())
}

/// The steps that every pair of look-alikes can take, less than half of what it gets by default.
const STEPS: u64 = 40_000_000;

/// The pairs that take more steps. None of them has an isomorphism, and showing that means to try the choices at many edges of
/// the base graph.
const TOO_HARD: [&str; 3] = [
    "desargues-by-role-one-twist",
    "petersen-30-11-by-vertex-one-twist",
    "petersen-30-11-by-role-one-twist",
];

#[test]
fn every_pair_of_look_alikes_gets_its_verdict() -> anyhow::Result<()> {
    let options = iso::Options::new().budget(STEPS);
    for LookAlikes { name, verdict, left, right } in look_alikes().into_iter().filter(|pair| !TOO_HARD.contains(&pair.name.as_str())) {
        // The order of the nodes decides which pairs are tried first. A mapping that is missed in one order can be found in
        // another, so small graphs that have one come in many orders.
        let orders = match (verdict, left.node_count()) {
            _ if name == "prism-50" => 20,
            (Verdict::Isomorphic, ..20) => 100,
            (Verdict::Isomorphic, 20..110) => 8,
            (Verdict::Isomorphic | Verdict::Distinct, _) => 1,
        };
        for seed in 1..=orders {
            let (left, right) = (document(&left, seed)?, document(&right, seed + 1000)?);
            assert_eq!(options.isomorphic(&left, &right), Ok(verdict == Verdict::Isomorphic), "{name}, order {seed}");
        }
    }
    Ok(())
}

#[test]
fn graphs_of_two_kinds_that_agree_in_every_count_are_sorted() -> anyhow::Result<()> {
    let of = |kinds: &str| {
        let graphs = kinds.chars().map(|kind| if kind == 'r' { rook(4) } else { shrikhande() });
        graphs.reduce(|all, graph| all.beside(&graph)).context("no graph")
    };
    // The nodes of the last two graphs have a colour of their own, so those are never compared with the others.
    let half_coloured = |kinds: &str| anyhow::Ok(of(kinds)?.with_colours((0..64).map(|node| node / 32).collect()));
    let (many, sorted) = ("rs".repeat(30), ["s".repeat(30), "r".repeat(30)].concat());
    for (first, second, expected) in [
        (of("r")?, of("s")?, false),
        (of("rs")?, of("sr")?, true),
        (of("rsrsrrss")?, of("ssssrrrr")?, true),
        (of("rrrs")?, of("rrss")?, false),
        (of("rsss")?, of("rrss")?, false),
        (half_coloured("rsrs")?, half_coloured("srsr")?, true),
        (half_coloured("rsrr")?, half_coloured("rrrs")?, false),
        (of(&many)?, of(&sorted)?, true),
    ] {
        let (first, second) = (document(&first, 1)?, document(&second, 2)?);
        assert_eq!(iso::isomorphic(&first, &second)?, expected);
        assert_eq!(iso::isomorphic(&second, &first)?, expected);
    }
    Ok(())
}

#[test]
fn the_only_mapping_of_a_graph_without_symmetry_is_found() -> anyhow::Result<()> {
    for seed in 1..=200 {
        let (first, first_nodes) = frucht().document(seed)?;
        let (second, second_nodes) = frucht().document(seed + 1000)?;
        let bijection = iso::bijection(&first, &second)?.context("the graph is isomorphic to itself")?;
        for (node, partner) in first_nodes.iter().zip(second_nodes) {
            assert_eq!(bijection.get(*node), Some(partner), "order {seed}");
        }
    }
    Ok(())
}

#[test]
fn a_pair_that_is_too_hard_gets_no_answer() -> anyhow::Result<()> {
    let pairs: Vec<LookAlikes> = look_alikes().into_iter().filter(|pair| TOO_HARD.contains(&pair.name.as_str())).collect();
    assert_eq!(pairs.len(), TOO_HARD.len());
    let options = iso::Options::new().budget(STEPS / 40);
    for LookAlikes { name, left, right, .. } in pairs {
        let (left, right) = (document(&left, 1)?, document(&right, 2)?);
        let error = options.isomorphic(&left, &right).err();
        assert_eq!(error.map(|error| error.kind()), Some(IsoErrorKind::BudgetExceeded), "{name}");
    }
    Ok(())
}

#[test]
fn a_small_budget_stops_the_smallest_pair_of_cai_fuerer_and_immerman() -> anyhow::Result<()> {
    let pair = look_alikes().into_iter().find(|pair| pair.name == "complete-4-by-role-one-twist").unwrap();
    let (left, right) = (document(&pair.left, 1)?, document(&pair.right, 2)?);
    let error = iso::Options::new().budget(5_000).isomorphic(&left, &right).unwrap_err();
    assert_eq!((error.kind(), error.budget()), (IsoErrorKind::BudgetExceeded, Some(5_000)));
    assert!(!iso::isomorphic(&left, &right)?);
    Ok(())
}

/// A statement between numbered blank nodes, as its subject, one of two predicates and its object.
///
/// All statements are in the default graph. RDFC-1.0 hashes the predicate and the position of a related node (section 4.7), and
/// neither the graph of the statement nor the position of the node it is related to. So isomorphic datasets with several
/// graphs can have different canonical forms.
type Statement = (u8, bool, u8);

/// Statements between a few blank nodes, which are often alike.
fn statements() -> impl Strategy<Value = Vec<Statement>> {
    vec((0..5_u8, weighted(0.2), 0..5_u8), 1..12)
}

/// The document of some statements.
fn lekton_document(statements: &[Statement]) -> anyhow::Result<Document> {
    let mut document = Document::new();
    for (subject, predicate, object) in statements {
        let mut node = |number: u8| document.blank(&format!("n{number}"));
        let (subject, object) = (node(*subject)?, node(*object)?);
        let predicate = if *predicate { rdf::FIRST } else { rdf::REST };
        document.insert(Triple::new(subject, predicate, object)?)?;
    }
    Ok(document)
}

/// The canonical form of some statements, from an implementation of RDFC-1.0 that is no part of `lekton`.
fn canonical_form(statements: &[Statement]) -> anyhow::Result<String> {
    let node = |number: u8| BlankNode::new(format!("n{number}"));
    let mut quads = Vec::new();
    for (subject, predicate, object) in statements {
        let predicate = NamedNode::new(if *predicate { "http://example.com/a" } else { "http://example.com/b" })?;
        quads.push(ModelQuad::new(node(*subject)?, predicate, node(*object)?, ModelGraphName::DefaultGraph));
    }
    Ok(rdf_canon::canonicalize_quads(&quads)?)
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 512, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn datasets_are_isomorphic_exactly_when_their_canonical_forms_are_equal(
        first in statements(),
        names in Just((0..5_u8).collect::<Vec<u8>>()).prop_shuffle(),
        exchanged in option::of((0..12_usize, 0..12_usize)),
        other in option::weighted(0.1, statements()),
    ) {
        // The second dataset is the first one with other names, in most cases after two of its objects changed places.
        let name = |number: u8| names[usize::from(number)];
        let mut second: Vec<Statement> = first.iter().map(|(subject, predicate, object)| (name(*subject), *predicate, name(*object))).collect();
        if let Some((one, two)) = exchanged {
            let (one, two) = (one % second.len(), two % second.len());
            (second[one].2, second[two].2) = (second[two].2, second[one].2);
        }
        let second = other.unwrap_or(second);
        let expected = canonical_form(&first).unwrap() == canonical_form(&second).unwrap();
        let (first, second) = (lekton_document(&first).unwrap(), lekton_document(&second).unwrap());
        assert_eq!(iso::isomorphic(&first, &second).unwrap(), expected);
    }
}
