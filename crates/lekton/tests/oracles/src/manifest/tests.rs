//! Each way a manifest can be wrong is reported with the entry at fault.

use crate::manifest::{ManifestError, json_ld, turtle};
use std::{error::Error, path::Path};

/// The prefixes and the list of the one entry `<#one>`, which every Turtle manifest below starts with.
const LIST: &str = "
    @prefix mf: <http://www.w3.org/2001/sw/DataAccess/tests/test-manifest#> .
    @prefix rdf: <http://www.w3.org/1999/02/22-rdf-syntax-ns#> .
    @prefix rdfc: <https://w3c.github.io/rdf-canon/tests/vocab#> .
    @prefix rdft: <http://www.w3.org/ns/rdftest#> .
    <> mf:entries (<#one>) .
";

/// The error of a Turtle manifest.
fn turtle_error(manifest: &str) -> ManifestError {
    turtle::cases(Path::new("manifest.ttl"), manifest.as_bytes(), Path::new("suite")).unwrap_err()
}

/// The error of a JSON manifest.
fn json_error(manifest: &str) -> ManifestError {
    json_ld::cases(Path::new("manifest.jsonld"), manifest.as_bytes(), Path::new("suite")).unwrap_err()
}

#[test]
fn an_entry_of_a_turtle_manifest_is_checked() {
    for (entry, message) in [
        ("<#one> mf:action <one.nq> .", "`one` has no type"),
        ("<#one> a rdft:TestNQuadsPositiveSyntax .", "`one` has no action"),
        (
            "<#one> a rdft:TestTurtleEval ; mf:action <one.nq> .",
            "`one` has the unknown value `http://www.w3.org/ns/rdftest#TestTurtleEval`",
        ),
        (
            "<#one> a rdft:TestNQuadsPositiveSyntax ; mf:action <http://elsewhere.invalid/one.nq> .",
            "`one` has the unknown value `http://elsewhere.invalid/one.nq`",
        ),
        (
            "<#one> a rdfc:RDFC10EvalTest ; mf:action <one.nq> ; rdfc:hashAlgorithm \"SHA1\" .",
            "`one` has the unknown value `SHA1`",
        ),
        (
            "<#one> a rdfc:RDFC10EvalTest ; mf:action <one.nq> ; rdfc:hashAlgorithm <SHA256> .",
            "`one` has no hashAlgorithm",
        ),
    ] {
        let error = turtle_error(&format!("{LIST}{entry}"));
        assert_eq!(error.to_string(), message);
        assert!(error.source().is_none());
    }
}

#[test]
fn a_turtle_manifest_is_checked() {
    let without_entries = turtle_error("<> a <http://example.com/Manifest> .");
    assert_eq!(without_entries.to_string(), "`manifest` has no entries");
    let list = "
        @prefix mf: <http://www.w3.org/2001/sw/DataAccess/tests/test-manifest#> .
        @prefix rdf: <http://www.w3.org/1999/02/22-rdf-syntax-ns#> .
        <> mf:entries <#list> .
    ";
    assert_eq!(turtle_error(list).to_string(), "`list` has no first");
    let first = format!("{list}<#list> rdf:first <#one> . <#one> a <http://www.w3.org/ns/rdftest#TestNQuadsPositiveSyntax> ; mf:action <one.nq> .");
    assert_eq!(turtle_error(&first).to_string(), "`list` has no rest");
    let syntax = turtle_error("<> <");
    assert!(matches!(syntax, ManifestError::Turtle { .. }));
    assert!(syntax.to_string().starts_with("invalid turtle in manifest.ttl: "));
    assert!(syntax.source().is_some());
}

#[test]
fn a_json_manifest_is_checked() {
    for (manifest, message) in [
        ("{}", "`manifest` has no sequence"),
        ("{\"sequence\": [{}]}", "`manifest` has no @id"),
        ("{\"sequence\": [{\"@id\": \"#one\"}]}", "`one` has no @type"),
        (
            "{\"sequence\": [{\"@id\": \"#one\", \"@type\": [\"jld:ToRDFTest\"]}]}",
            "`one` has the unknown value `jld:ToRDFTest`",
        ),
        (
            "{\"sequence\": [{\"@id\": \"#one\", \"@type\": [\"jld:PositiveSyntaxTest\"]}]}",
            "`one` has no input",
        ),
    ] {
        let error = json_error(manifest);
        assert_eq!(error.to_string(), message);
        assert!(error.source().is_none());
    }
    let syntax = json_error("{");
    assert!(matches!(syntax, ManifestError::Json { .. }));
    assert!(syntax.to_string().starts_with("invalid json in manifest.jsonld: "));
    assert!(syntax.source().is_some());
}

#[test]
fn a_manifest_that_is_not_there_is_a_read_error() {
    for error in [turtle::load(Path::new("no-such-suite")), json_ld::load(Path::new("no-such-suite"))] {
        let error = error.unwrap_err();
        assert!(matches!(error, ManifestError::Read { .. }));
        assert!(error.to_string().starts_with("cannot read no-such-suite"));
        assert!(error.source().is_some());
    }
}
