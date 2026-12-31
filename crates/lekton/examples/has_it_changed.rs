//! How do I find out whether data has changed since the last time?
//!
//! You need this when you fetch the same data again and again and only want to work on what is new. Store the hash of the
//! canonical form, and compare it with the hash of the new data.
//!
//! Don't hash the file. Many programs write the same data in another order each time, and give the blank nodes other
//! labels. The file then differs although nothing has changed. The text that a `Document` prints has the same problem.

use lekton::{canon, nquads};
use std::error::Error;

/// The offer for a lamp on Monday.
const MONDAY: &str = r#"
<http://example.org/lamp> <https://schema.org/offers> _:offer .
_:offer <https://schema.org/price> "19.90" .
"#;

/// The same offer on Tuesday, in another order and with another label.
const TUESDAY: &str = r#"
_:b0 <https://schema.org/price> "19.90" .
<http://example.org/lamp> <https://schema.org/offers> _:b0 .
"#;

/// The offer on Wednesday, with a new price.
const WEDNESDAY: &str = r#"
_:b0 <https://schema.org/price> "14.90" .
<http://example.org/lamp> <https://schema.org/offers> _:b0 .
"#;

/// The hash to store, as hexadecimal digits.
fn fingerprint(text: &str) -> Result<String, Box<dyn Error>> {
    Ok(canon::canonicalize(&nquads::parse(text)?)?.hash().to_string())
}

/// Whether `text` says something else than the data with the hash `stored`.
fn has_changed(text: &str, stored: &str) -> Result<bool, Box<dyn Error>> {
    Ok(!canon::canonicalize(&nquads::parse(text)?)?.hash().matches_hex(stored))
}

fn main() -> Result<(), Box<dyn Error>> {
    let stored = fingerprint(MONDAY)?;
    println!("{stored}");
    assert!(!has_changed(TUESDAY, &stored)?);
    assert!(has_changed(WEDNESDAY, &stored)?);

    // As text, the first two are different.
    assert_ne!(MONDAY, TUESDAY);
    assert_ne!(nquads::parse(MONDAY)?.to_string(), nquads::parse(TUESDAY)?.to_string());
    Ok(())
}
