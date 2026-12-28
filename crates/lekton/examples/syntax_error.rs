//! Reads a text with a mistake, and shows where it is.
//!
//! ```text
//! line 3, column 40
//! "Bob .
//! ```
//!
//! The error itself prints as a sentence with the same place, which says what is wrong and what is allowed.

use lekton::nquads;

/// The name of Bob has no closing quote.
const TEXT: &str = r#"
<http://example.com/alice> <http://xmlns.com/foaf/0.1/name> "Alice" .
_:bob <http://xmlns.com/foaf/0.1/name> "Bob .
"#;

fn main() {
    match nquads::parse(TEXT) {
        Ok(document) => print!("{document}"),
        Err(error) => {
            println!("line {}, column {}", error.line(), error.column());
            println!("{}", TEXT.get(error.span()).unwrap_or_default());
            eprintln!("{error}");
        }
    }
}
