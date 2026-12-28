//! `lekton-canon` against published canonical forms and hashes beside the W3C suite, and against another implementation.
#![cfg(all(feature = "canon", feature = "nquads"))]

use anyhow::bail;
use lekton::{
    canon::{Canonical, HashAlgorithm, Options},
    nquads::parse,
};
use lekton_oracles::{corpus, relabelling::scrambled, suite};
use proptest::{bool::weighted, collection::vec, prelude::*};
use rdf_canon_model::{BlankNode, GraphName, NamedNode, Quad};
use sha2::{Digest, Sha256, Sha384, Sha512};
use std::{
    fs,
    io,
    path::{Path, PathBuf},
};

/// The files below a folder of the suites, by path.
fn files(folder: &str) -> io::Result<Vec<PathBuf>> {
    corpus::files(&suite::root().join(folder), &[""])
}

/// The canonical form of a text.
fn canonicalize(text: &str, algorithm: HashAlgorithm) -> anyhow::Result<Canonical> {
    Ok(Options::new().hash_algorithm(algorithm).canonicalize(&parse(text)?)?)
}

/// The hash function of RDFC-1.0 that the cryptosuite of a vector uses, which its folder or its name tells.
fn algorithm(path: &Path) -> HashAlgorithm {
    let path = path.to_string_lossy();
    if path.contains("p384") {
        HashAlgorithm::Sha384
    } else if path.contains("p521") {
        HashAlgorithm::Sha512
    } else {
        HashAlgorithm::Sha256
    }
}

/// The hash with as many hexadecimal digits as a published one has.
fn published_hash(text: &str, digits: usize) -> anyhow::Result<String> {
    let bytes = match digits {
        64 => Sha256::digest(text).to_vec(),
        96 => Sha384::digest(text).to_vec(),
        128 => Sha512::digest(text).to_vec(),
        other => bail!("no hash has {other} digits"),
    };
    let digits: Vec<String> = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(digits.concat())
}

#[test]
fn documents_of_the_data_integrity_suites_have_their_published_hashes() -> anyhow::Result<()> {
    let files = files("data-integrity")?;
    let hashes: Vec<&PathBuf> = files
        .iter()
        .filter(|path| path.extension().is_some_and(|extension| extension == "hash"))
        .collect();
    assert_eq!(hashes.len(), 26);
    let mut algorithms = [0; 3];
    for path in hashes {
        let name = path.display();
        let text = fs::read_to_string(path.with_extension("nq"))?;
        let published = fs::read_to_string(path)?;
        let algorithm = algorithm(path);
        let canonical = canonicalize(&scrambled(&parse(&text)?), algorithm)?;
        assert_eq!(canonical.as_str(), text, "{name}");
        assert_eq!(published_hash(canonical.as_str(), published.trim().len())?, published.trim(), "{name}");
        if canonical.hash().as_bytes().len() * 2 == published.trim().len() {
            assert_eq!(canonical.hash().to_string(), published.trim(), "{name}");
        }
        algorithms[canonical.hash().as_bytes().len() / 16 - 2] += 1;
    }
    // SHA-256 for Ed25519, Ed448 and P-256, SHA-384 for P-384 and SHA-512 for P-521.
    assert_eq!(algorithms, [14, 8, 4]);
    Ok(())
}

#[test]
fn documents_of_the_selective_disclosure_suites_have_their_canonical_forms() -> anyhow::Result<()> {
    let files = files("data-integrity/selective")?;
    let mut count = 0;
    for path in &files {
        let text = path.to_string_lossy();
        let Some(name) = text.strip_suffix("-c14n.nq") else {
            continue;
        };
        let expected = fs::read_to_string(path)?;
        let relabelled = fs::read_to_string(format!("{name}-hmac.nq"))?;
        assert_eq!(canonicalize(&relabelled, algorithm(path))?.as_str(), expected, "{name}");
        count += 1;
    }
    assert_eq!((count, files.len()), (11, 22));
    Ok(())
}

/// Checks that each input has its canonical form, and that there are so many.
fn assert_forms(folder: &str, ending: &str, count: usize) -> anyhow::Result<()> {
    let mut found = 0;
    for path in files(folder)? {
        if let Some(name) = path.to_string_lossy().strip_suffix("-in.nq") {
            let expected = fs::read_to_string(format!("{name}{ending}"))?;
            let input = fs::read_to_string(&path)?;
            assert_eq!(canonicalize(&input, HashAlgorithm::Sha256)?.as_str(), expected, "{name}");
            found += 1;
        }
    }
    assert_eq!(found, count);
    Ok(())
}

#[test]
fn datasets_of_the_urdna2015_suite_have_their_canonical_forms() -> anyhow::Result<()> {
    assert_forms("urdna2015", "-urdna2015.nq", 45)
}

#[test]
fn repeated_neighbours_in_graphs_named_by_blank_nodes_are_told_apart() -> anyhow::Result<()> {
    assert_forms("oxigraph-canon", "-rdfc10.nq", 1)
}

/// A statement between two numbered blank nodes, as its subject, one of two predicates and its object.
type Statement = (u8, bool, u8);

/// Statements between a few blank nodes, which are often alike.
///
/// The other implementation is an oracle only within limits. It hashes a statement twice for a node that the statement holds twice, where
/// RDFC-1.0 section 4.4.3, step 2.1, speaks of a set. It also takes the temporary identifier `b10` for an earlier one than
/// `b2`, where step 5.3.1 asks for the order in which they were issued. So no node is a neighbour of itself here, and there are
/// fewer than eleven nodes.
fn statements() -> impl Strategy<Value = Vec<Statement>> {
    let statement = (0..7_u8, weighted(0.2), 1..7_u8);
    vec(
        statement.prop_map(|(subject, predicate, distance)| (subject, predicate, (subject + distance) % 7)),
        1..12,
    )
}

/// The canonical form that the other implementation gives, with all statements in the named graph if there is one.
fn oracle(statements: &[Statement], graph: Option<&str>) -> anyhow::Result<String> {
    let blank = |number: u8| BlankNode::new(format!("n{number}"));
    let graph = match graph {
        Some(name) => NamedNode::new(name)?.into(),
        None => GraphName::DefaultGraph,
    };
    let mut quads = Vec::new();
    for (subject, predicate, object) in statements {
        let predicate = NamedNode::new(name(*predicate))?;
        quads.push(Quad::new(blank(*subject)?, predicate, blank(*object)?, graph.clone()));
    }
    Ok(rdf_canon::canonicalize_quads(&quads)?)
}

/// The IRI of a predicate.
const fn name(predicate: bool) -> &'static str {
    if predicate { "http://example.com/p" } else { "http://example.com/q" }
}

/// The canonical form that `lekton` gives for the same dataset.
fn form(statements: &[Statement], graph: Option<&str>) -> anyhow::Result<String> {
    let graph = graph.map(|name| format!("<{name}> ")).unwrap_or_default();
    let line = |(subject, predicate, object): &Statement| format!("_:n{subject} <{}> _:n{object} {graph}.\n", name(*predicate));
    let lines: Vec<String> = statements.iter().map(line).collect();
    Ok(canonicalize(&lines.concat(), HashAlgorithm::Sha256)?.into_string())
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 4_000, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn random_datasets_have_the_form_that_the_reference_gives(statements in statements(), is_named in any::<bool>()) {
        let graph = is_named.then_some("http://example.com/g");
        prop_assert_eq!(form(&statements, graph).unwrap(), oracle(&statements, graph).unwrap());
    }
}
