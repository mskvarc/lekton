//! `lekton-nquads` against the W3C suite, against a grammar and another parser, and against itself after writing.
#![cfg(feature = "nquads")]

use anyhow::Context;
use lekton::{
    nquads::{ParseErrorKind, parse},
    rdf::{Document, iso::isomorphic},
};
use lekton_oracles::{
    grammar::Format,
    manifest::{CaseKind, load},
    readers::Readers,
    spelling::{broken_line, quad},
    suite::Suite,
};
use proptest::{
    collection::vec,
    prelude::{ProptestConfig, prop_assert, prop_assert_eq, proptest},
};
use std::{
    fs,
    io,
    path::{Path, PathBuf},
    sync::LazyLock,
};

/// Reads a file of N-Quads.
fn read(path: &Path) -> anyhow::Result<Document> {
    parse(&fs::read_to_string(path)?).with_context(|| path.display().to_string())
}

#[test]
fn n_quads_suite_runs_every_case() {
    let cases = load(Suite::NQuads).unwrap();
    for case in &cases {
        let text = fs::read_to_string(&case.action).unwrap();
        let read = parse(&text);
        match case.kind {
            CaseKind::PositiveSyntax => assert!(read.is_ok(), "{}: {}", case.id, read.unwrap_err()),
            CaseKind::NegativeSyntax => assert!(read.is_err(), "{} was read", case.id),
            CaseKind::CanonicalForm | CaseKind::CanonicalMap | CaseKind::CanonicalRefusal | CaseKind::Evaluation | CaseKind::EvaluationRefusal => {
                panic!("{} is no syntax test", case.id)
            }
        }
    }
    eprintln!("suite rdf-n-quads: passed={} skipped=0", cases.len());
    assert_eq!(cases.len(), 87);
}

#[test]
fn a_written_reserved_datatype_is_refused_also_where_the_reference_reads_it() {
    let readers = Readers::new().unwrap();
    for name in ["langString", "dirLangString"] {
        let text = format!("<http://e.x/s> <http://e.x/p> \"o\"^^<http://www.w3.org/1999/02/22-rdf-syntax-ns#{name}> .");
        let verdict = readers.read(&text, Format::NQuads).unwrap();
        assert_eq!(verdict, Err(ParseErrorKind::ReservedDatatype), "{name}");
    }
}

/// The expected files with a blank node as a predicate, which only generalized RDF allows.
const GENERALIZED: [&str; 2] = ["0118-out.nq", "e075-out.nq"];

#[test]
fn every_expected_file_of_the_to_rdf_suite_survives_being_written() {
    let cases = load(Suite::JsonLdToRdf).unwrap();
    let expected: Vec<&PathBuf> = cases.iter().filter_map(|case| case.result.as_ref()).collect();
    assert_eq!(expected.len(), 345);
    for path in expected {
        if GENERALIZED.iter().any(|name| path.ends_with(name)) {
            let refused = parse(&fs::read_to_string(path).unwrap()).map_err(|error| error.kind());
            assert_eq!(refused.err(), Some(ParseErrorKind::InvalidPosition), "{}", path.display());
            continue;
        }
        let document = read(path).unwrap();
        let written = document.to_string();
        let again = parse(&written).with_context(|| path.display().to_string()).unwrap();
        assert_eq!(again.dataset().len(), document.dataset().len());
        assert!(isomorphic(&document, &again).unwrap(), "{}", path.display());
    }
}

/// The readers of the random texts.
static READERS: LazyLock<io::Result<Readers>> = LazyLock::new(Readers::new);

proptest! {
    #![proptest_config(ProptestConfig { cases: 512, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn valid_statements_are_read_as_the_references_read_them(lines in vec(quad(), 0..6)) {
        let text = lines.concat();
        prop_assert_eq!(READERS.as_ref().unwrap().read(&text, Format::NQuads).unwrap(), Ok(lines.len()), "{}", text);
    }

    #[test]
    fn a_text_with_mistakes_is_refused_exactly_when_the_references_refuse_it(text in broken_line()) {
        let verdict = READERS.as_ref().unwrap().read(&text, Format::NQuads);
        prop_assert!(verdict.is_ok(), "{:?}: {:?}", text, verdict);
    }

    #[test]
    fn what_is_read_survives_being_written(lines in vec(quad(), 0..12)) {
        let document = parse(&lines.concat()).unwrap();
        let again = parse(&document.to_string()).unwrap();
        prop_assert!(isomorphic(&document, &again).unwrap());
    }
}
