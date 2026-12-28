//! Compares two documents that give their blank nodes different labels.
//!
//! ```text
//! the same: true
//! the same after a change: false
//! ```

use lekton::{nquads, rdf::iso};

/// Someone called Alice who knows someone.
const FIRST: &str = r#"
_:alice <http://xmlns.com/foaf/0.1/name> "Alice" .
_:alice <http://xmlns.com/foaf/0.1/knows> _:bob .
"#;

/// The same statements in another order and with other labels.
const SECOND: &str = r#"
_:b0 <http://xmlns.com/foaf/0.1/knows> _:b1 .
_:b0 <http://xmlns.com/foaf/0.1/name> "Alice" .
"#;

/// Here the one who is known is called Alice.
const CHANGED: &str = r#"
_:b0 <http://xmlns.com/foaf/0.1/knows> _:b1 .
_:b1 <http://xmlns.com/foaf/0.1/name> "Alice" .
"#;

fn main() -> anyhow::Result<()> {
    let first = nquads::parse(FIRST)?;
    let second = nquads::parse(SECOND)?;
    let changed = nquads::parse(CHANGED)?;

    println!("the same: {}", iso::isomorphic(&first, &second)?);
    println!("the same after a change: {}", iso::isomorphic(&first, &changed)?);
    Ok(())
}
