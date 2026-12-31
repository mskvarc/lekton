//! How do I take the statements that I need out of a very large file?
//!
//! Read the file line by line, and write the lines that you want to keep. A line holds one statement at most, so each of
//! them can be parsed alone. A `Dictionary` keeps all terms that it has seen. With a new one for each line, the program
//! needs the same memory for a file of any size. The labels of the blank nodes stay right, because the lines are passed on
//! as they are.
//!
//! Don't search the text of the line for the IRI. `https://schema.org/price` is also the beginning of
//! `https://schema.org/priceCurrency`, and it can be part of a description.

use lekton::{nquads, rdf::Dictionary};
use std::{
    error::Error,
    io::{BufRead, Write},
};

/// The property to keep.
const PRICE: &str = "https://schema.org/price";

/// The offer of a lamp.
const FILE: &str = r#"<http://example.org/lamp> <https://schema.org/offers> _:b0 .
_:b0 <https://schema.org/price> "19.90" .
_:b0 <https://schema.org/priceCurrency> "EUR" .
_:b0 <https://schema.org/description> "See https://schema.org/price" .
"#;

/// Copies the statements with the property [`PRICE`] from `file` to `kept`.
fn keep_prices(file: impl BufRead, mut kept: impl Write) -> Result<(), Box<dyn Error>> {
    for (index, line) in file.lines().enumerate() {
        let line = line?;
        let mut terms = Dictionary::new();
        let price = terms.iri(PRICE)?;
        for statement in nquads::statements(&line, &mut terms) {
            // The error counts lines from the start of its text, which is this one line.
            let statement = statement.map_err(|error| format!("line {}: {}", index + 1, error.message()))?;
            if statement.quad().predicate() == price {
                writeln!(kept, "{line}")?;
            }
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    // In your program, these are a `BufReader` and a `BufWriter`, each around a `File`.
    let mut kept = Vec::new();
    keep_prices(FILE.as_bytes(), &mut kept)?;
    assert_eq!(String::from_utf8(kept)?, "_:b0 <https://schema.org/price> \"19.90\" .\n");

    let found_as_text = FILE.lines().filter(|line| line.contains(PRICE)).count();
    assert_eq!(found_as_text, 3);
    Ok(())
}
