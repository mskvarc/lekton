//! Canonicalizes a document, and prints the canonical N-Quads and their SHA-256 as 64 hexadecimal digits.
//!
//! ```text
//! _:c14n0 <http://xmlns.com/foaf/0.1/name> "Alice" .
//! 523c5f789eac12451c68336c7922dc41e450b107a6094045e51656c727631d28
//! ```

use lekton::{canon, nquads};

/// A statement about a blank node.
const TEXT: &str = r#"
_:someone <http://xmlns.com/foaf/0.1/name> "Alice" .
"#;

fn main() -> anyhow::Result<()> {
    let document = nquads::parse(TEXT)?;
    let canonical = canon::canonicalize(&document)?;
    print!("{canonical}");
    println!("{}", canonical.hash());
    Ok(())
}
