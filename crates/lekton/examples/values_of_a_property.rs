//! Finds every value of one property of one subject. The order of the values is not specified.
//!
//! ```text
//! "Alice"
//! "Alicja"@pl
//! ```

use lekton::{nquads, rdf::Pattern};

/// A person with two names, and another person.
const TEXT: &str = r#"
<http://example.com/alice> <http://xmlns.com/foaf/0.1/name> "Alice" .
<http://example.com/alice> <http://xmlns.com/foaf/0.1/name> "Alicja"@pl .
<http://example.com/bob> <http://xmlns.com/foaf/0.1/name> "Bob" .
"#;

fn main() -> anyhow::Result<()> {
    let document = nquads::parse(TEXT)?;
    let (Some(alice), Some(name)) = (document.get_iri("http://example.com/alice"), document.get_iri("http://xmlns.com/foaf/0.1/name")) else {
        return Ok(());
    };

    for value in document.objects(Pattern::ANY.subject(alice).predicate(name)) {
        println!("{}", value.display(&document));
    }
    Ok(())
}
