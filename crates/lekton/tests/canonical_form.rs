//! The lines that are written, held to the tests of canonical N-Triples and canonical N-Quads.
#![cfg(feature = "nquads")]

use anyhow::Context;
use lekton::{nquads::statements, rdf::Dictionary};
use lekton_oracles::suite;
use std::{fmt::Write, fs};

/// The statements of a text, one line for each in the order of the text, with the blank node labels of the text.
fn canonical_lines(text: &str) -> anyhow::Result<String> {
    let mut dictionary = Dictionary::new();
    let mut read = statements(text, &mut dictionary);
    let quads = read
        .by_ref()
        .map(|statement| statement.map(|statement| statement.quad()))
        .collect::<Result<Vec<_>, _>>()?;
    let labels = read.into_blank_scope();
    let mut lines = String::new();
    for quad in quads {
        writeln!(lines, "{}", quad.display_with(&dictionary, |blank| labels.label(blank)))?;
    }
    Ok(lines)
}

#[test]
fn every_statement_is_written_in_its_canonical_form() -> anyhow::Result<()> {
    for format in ["n-triples", "n-quads"] {
        let folder = suite::root().join("canonical-form").join(format);
        let cases = fs::read_to_string(folder.join("cases.tsv"))?;
        for case in cases.lines() {
            let (input, expected) = case.split_once('\t').context("a case has two file names")?;
            let written = canonical_lines(&fs::read_to_string(folder.join(input))?)?;
            assert_eq!(written, fs::read_to_string(folder.join(expected))?, "{format}/{input}");
        }
        assert_eq!(cases.lines().count(), 36, "{format}");
    }
    Ok(())
}
