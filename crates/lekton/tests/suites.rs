//! Every suite loads whole, with the number of cases it is known to have and every file they name.

use lekton_oracles::{
    isomorphism::{Verdict, pairs},
    manifest::{Case, CaseHash, CaseKind, load},
    suite::{self, Suite},
};
use oxttl::NQuadsParser;
use std::{collections::HashSet, ffi::OsStr, fs};

/// The number of cases of each kind, in the order the kinds are given.
fn counts(cases: &[Case], kinds: &[CaseKind]) -> Vec<usize> {
    kinds.iter().map(|&kind| cases.iter().filter(|case| case.kind == kind).count()).collect()
}

/// Checks that ids are unique and that every file a case names is there.
fn assert_files_exist(cases: &[Case]) {
    let ids: HashSet<&str> = cases.iter().map(|case| case.id.as_str()).collect();
    assert_eq!(ids.len(), cases.len(), "two cases share an id");
    for case in cases {
        assert!(case.action.is_file(), "{}: no file {}", case.id, case.action.display());
        if let Some(result) = &case.result {
            assert!(result.is_file(), "{}: no file {}", case.id, result.display());
        }
    }
}

/// Checks the first and the last id, which holds the cases to the order of the manifest.
fn assert_ends(cases: &[Case], first: &str, last: &str) {
    assert_eq!(cases.first().map(|case| case.id.as_str()), Some(first));
    assert_eq!(cases.last().map(|case| case.id.as_str()), Some(last));
}

/// Checks every part of one case, with its files named from the folder of the suite.
fn assert_case(suite: Suite, cases: &[Case], id: &str, kind: CaseKind, action: &str, result: Option<&str>, hash: CaseHash) {
    let expected = Case {
        id: id.to_owned(),
        kind,
        action: suite.directory().join(action),
        result: result.map(|name| suite.directory().join(name)),
        hash,
    };
    assert_eq!(cases.iter().find(|case| case.id == id), Some(&expected));
}

#[test]
fn n_quads_suite_has_87_cases() {
    let cases = load(Suite::NQuads).unwrap();
    assert_eq!(cases.len(), 87);
    assert_eq!(counts(&cases, &[CaseKind::PositiveSyntax, CaseKind::NegativeSyntax]), [53, 34]);
    assert!(cases.iter().all(|case| case.result.is_none() && case.hash == CaseHash::Sha256));
    assert_ends(&cases, "nq-syntax-uri-01", "minimal_whitespace");
    let action = "nq-syntax-uri-01.nq";
    assert_case(
        Suite::NQuads,
        &cases,
        "nq-syntax-uri-01",
        CaseKind::PositiveSyntax,
        action,
        None,
        CaseHash::Sha256,
    );
    let action = "nq-syntax-bad-literal-01.nq";
    assert_case(
        Suite::NQuads,
        &cases,
        "nq-syntax-bad-literal-01",
        CaseKind::NegativeSyntax,
        action,
        None,
        CaseHash::Sha256,
    );
    assert_files_exist(&cases);
}

#[test]
fn n_triples_suite_has_70_cases() {
    let cases = load(Suite::NTriples).unwrap();
    assert_eq!(cases.len(), 70);
    assert_eq!(counts(&cases, &[CaseKind::PositiveSyntax, CaseKind::NegativeSyntax]), [41, 29]);
    assert!(cases.iter().all(|case| case.result.is_none() && case.hash == CaseHash::Sha256));
    assert_ends(&cases, "nt-syntax-file-01", "minimal_whitespace");
    let action = "nt-syntax-file-01.nt";
    assert_case(
        Suite::NTriples,
        &cases,
        "nt-syntax-file-01",
        CaseKind::PositiveSyntax,
        action,
        None,
        CaseHash::Sha256,
    );
    let action = "nt-syntax-bad-uri-01.nt";
    assert_case(
        Suite::NTriples,
        &cases,
        "nt-syntax-bad-uri-01",
        CaseKind::NegativeSyntax,
        action,
        None,
        CaseHash::Sha256,
    );
    assert_files_exist(&cases);
}

#[test]
fn rdf_canon_suite_has_86_cases() {
    let cases = load(Suite::RdfCanon).unwrap();
    assert_eq!(cases.len(), 86);
    let kinds = [CaseKind::CanonicalForm, CaseKind::CanonicalMap, CaseKind::CanonicalRefusal];
    assert_eq!(counts(&cases, &kinds), [64, 21, 1]);
    assert_eq!(cases.iter().filter(|case| case.hash == CaseHash::Sha384).count(), 2);
    assert!(cases.iter().all(|case| case.result.is_some() != (case.kind == CaseKind::CanonicalRefusal)));
    assert_ends(&cases, "test001c", "test077c");
    for (id, kind, action, result, hash) in [
        (
            "test001c",
            CaseKind::CanonicalForm,
            "rdfc10/test001-in.nq",
            Some("rdfc10/test001-rdfc10.nq"),
            CaseHash::Sha256,
        ),
        (
            "test003m",
            CaseKind::CanonicalMap,
            "rdfc10/test003-in.nq",
            Some("rdfc10/test003-rdfc10map.json"),
            CaseHash::Sha256,
        ),
        ("test074c", CaseKind::CanonicalRefusal, "rdfc10/test074-in.nq", None, CaseHash::Sha256),
        (
            "test075c",
            CaseKind::CanonicalForm,
            "rdfc10/test075-in.nq",
            Some("rdfc10/test075-rdfc10.nq"),
            CaseHash::Sha384,
        ),
    ] {
        assert_case(Suite::RdfCanon, &cases, id, kind, action, result, hash);
    }
    assert_files_exist(&cases);
}

#[test]
fn json_ld_to_rdf_suite_has_467_cases() {
    let cases = load(Suite::JsonLdToRdf).unwrap();
    assert_eq!(cases.len(), 467);
    let kinds = [CaseKind::Evaluation, CaseKind::EvaluationRefusal, CaseKind::PositiveSyntax];
    assert_eq!(counts(&cases, &kinds), [345, 106, 16]);
    assert!(cases.iter().all(|case| case.result.is_some() == (case.kind == CaseKind::Evaluation)));
    assert!(cases.iter().all(|case| case.hash == CaseHash::Sha256));
    assert_ends(&cases, "t0001", "twf07");
    for (id, kind, action, result) in [
        ("t0001", CaseKind::Evaluation, "toRdf/0001-in.jsonld", Some("toRdf/0001-out.nq")),
        ("tc029", CaseKind::EvaluationRefusal, "toRdf/c029-in.jsonld", None),
        ("tnt01", CaseKind::PositiveSyntax, "toRdf/nt01-in.jsonld", None),
    ] {
        assert_case(Suite::JsonLdToRdf, &cases, id, kind, action, result, CaseHash::Sha256);
    }
    assert_files_exist(&cases);
}

#[test]
fn every_skipped_case_of_the_to_rdf_suite_is_named_with_a_reason() {
    let list = fs::read_to_string(suite::root().join("json-ld-toRdf-skips.tsv")).unwrap();
    let cases = load(Suite::JsonLdToRdf).unwrap();
    let mut skipped = HashSet::new();
    for line in list.lines() {
        let (id, reason) = line.split_once('\t').unwrap();
        assert!(cases.iter().any(|case| case.id == id), "{id} is no case of the suite");
        assert!(!reason.trim().is_empty(), "{id} has no reason");
        assert!(skipped.insert(id), "{id} is listed twice");
    }
    assert!(["t0118", "te075"].iter().all(|id| skipped.contains(id)));
}

#[test]
fn every_suite_keeps_its_licence() {
    for suite in Suite::ALL {
        assert!(suite.directory().join("LICENSE.md").is_file(), "{suite:?}");
    }
}

#[test]
fn isomorphism_pairs_are_n_quads() {
    let pairs = pairs().unwrap();
    let isomorphic = pairs.iter().filter(|pair| pair.verdict == Verdict::Isomorphic).count();
    assert_eq!((isomorphic, pairs.len() - isomorphic), (406, 25));
    for pair in &pairs {
        let folder = match pair.verdict {
            Verdict::Isomorphic => "isomorphic",
            Verdict::Distinct => "distinct",
        };
        for (path, side) in [(&pair.left, "a"), (&pair.right, "b")] {
            assert_eq!(path.file_name(), Some(OsStr::new(&format!("{}-{side}.nq", pair.name))));
            assert_eq!(path.parent().and_then(|parent| parent.file_name()), Some(OsStr::new(folder)));
            let text = fs::read(path).unwrap();
            let quads: Result<Vec<_>, _> = NQuadsParser::new().for_slice(&text).collect();
            assert!(quads.is_ok_and(|quads| !quads.is_empty()), "{}", path.display());
        }
    }
}
