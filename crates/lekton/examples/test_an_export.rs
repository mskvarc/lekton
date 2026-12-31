//! How do I test code that writes RDF?
//!
//! Compare the output with a file that you wrote by hand, and use `isomorphic` for it. If they differ, list the lines that
//! only one of the canonical forms has, so that you see what is wrong.
//!
//! Don't compare the texts. The order of the lines and the labels of the blank nodes aren't part of the data, so such a
//! test breaks when nothing is wrong. The list of lines is only a hint too, because one change can give several blank nodes
//! another label.

use lekton::{
    canon,
    nquads,
    rdf::{Document, iso},
};
use std::{collections::BTreeSet, error::Error};

/// What the export should write.
const EXPECTED: &str = r#"
<http://example.org/lamp> <https://schema.org/offers> _:offer .
_:offer <https://schema.org/price> "19.90" .
"#;

/// The code to test. It writes the offer for a lamp.
fn export(price: &str) -> String {
    format!(
        r#"_:b0 <https://schema.org/price> "{price}" .
<http://example.org/lamp> <https://schema.org/offers> _:b0 .
"#
    )
}

/// The lines that only one of the two documents has, or nothing if they say the same.
fn differences(actual: &Document, expected: &Document) -> Result<Vec<String>, Box<dyn Error>> {
    if iso::isomorphic(actual, expected)? {
        return Ok(Vec::new());
    }
    let (actual, expected) = (canon::canonicalize(actual)?, canon::canonicalize(expected)?);
    let actual: BTreeSet<&str> = actual.as_str().lines().collect();
    let expected: BTreeSet<&str> = expected.as_str().lines().collect();
    let missing = expected.difference(&actual).map(|line| format!("- {line}"));
    let unexpected = actual.difference(&expected).map(|line| format!("+ {line}"));
    Ok(missing.chain(unexpected).collect())
}

fn main() -> Result<(), Box<dyn Error>> {
    let expected = nquads::parse(EXPECTED)?;
    let right = nquads::parse(&export("19.90"))?;
    assert_eq!(differences(&right, &expected)?, Vec::<String>::new());

    let wrong = nquads::parse(&export("1990"))?;
    assert_eq!(
        differences(&wrong, &expected)?,
        [
            "- _:c14n0 <https://schema.org/price> \"19.90\" .",
            "+ _:c14n0 <https://schema.org/price> \"1990\" .",
        ]
    );

    assert_ne!(export("19.90"), EXPECTED);
    Ok(())
}
