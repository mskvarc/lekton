//! `lekton-canon` against the W3C suite.
#![cfg(all(feature = "canon", feature = "nquads"))]

use anyhow::{Context, bail};
use lekton::{
    canon::{CanonErrorKind, HashAlgorithm, Options},
    nquads::parse,
};
use lekton_oracles::{
    manifest::{Case, CaseHash, CaseKind, load},
    suite::Suite,
};
use std::{collections::BTreeMap, fs};

/// The options that a case asks for.
const fn options(case: &Case) -> Options {
    Options::new().hash_algorithm(match case.hash {
        CaseHash::Sha256 => HashAlgorithm::Sha256,
        CaseHash::Sha384 => HashAlgorithm::Sha384,
    })
}

/// The expected output of a case.
fn expected(case: &Case) -> anyhow::Result<String> {
    Ok(fs::read_to_string(case.result.as_ref().context("the case has no result")?)?)
}

/// Runs one case.
fn run(case: &Case) -> anyhow::Result<()> {
    let document = parse(&fs::read_to_string(&case.action)?)?;
    let canonical = options(case).canonicalize(&document);
    match case.kind {
        CaseKind::CanonicalForm => assert_eq!(canonical?.as_str(), expected(case)?, "{}", case.id),
        CaseKind::CanonicalMap => {
            let canonical = canonical?;
            let issued: BTreeMap<&str, &str> = canonical
                .labels()
                .filter_map(|(blank, label)| Some((document.blank_scope().label(blank)?, label)))
                .collect();
            let expected = expected(case)?;
            assert_eq!(issued, serde_json::from_str(&expected)?, "{}", case.id);
            assert_eq!(issued.len(), document.blank_scope().len(), "{}", case.id);
        }
        CaseKind::CanonicalRefusal => {
            assert_eq!(canonical.err().map(|error| error.kind()), Some(CanonErrorKind::BudgetExceeded), "{}", case.id);
        }
        CaseKind::PositiveSyntax | CaseKind::NegativeSyntax | CaseKind::Evaluation | CaseKind::EvaluationRefusal => {
            bail!("{} is no canonicalization test", case.id)
        }
    }
    Ok(())
}

#[test]
fn rdf_canon_suite_runs_every_case() {
    let cases = load(Suite::RdfCanon).unwrap();
    for case in &cases {
        run(case).unwrap();
    }
    let count = |kind: CaseKind| cases.iter().filter(|case| case.kind == kind).count();
    let kinds = [CaseKind::CanonicalForm, CaseKind::CanonicalMap, CaseKind::CanonicalRefusal].map(count);
    let sha_384 = cases.iter().filter(|case| case.hash == CaseHash::Sha384).count();
    eprintln!("suite rdf-canon: passed={} skipped=0", cases.len());
    eprintln!(
        "suite rdf-canon: forms={} maps={} refusals={}, of these with SHA-384={sha_384}",
        kinds[0], kinds[1], kinds[2]
    );
    assert_eq!((cases.len(), kinds, sha_384), (86, [64, 21, 1], 2));
}
