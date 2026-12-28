//! Builds three triples in code and prints them as N-Triples. The order of the lines is not specified.
//!
//! ```text
//! <http://example.com/alice> <http://xmlns.com/foaf/0.1/name> "Alice" .
//! <http://example.com/alice> <http://xmlns.com/foaf/0.1/knows> <http://example.com/bob> .
//! <http://example.com/bob> <http://xmlns.com/foaf/0.1/name> "Bob" .
//! ```

use lekton::rdf::Document;

fn main() -> anyhow::Result<()> {
    let mut document = Document::new();
    let alice = document.iri("http://example.com/alice")?;
    let bob = document.iri("http://example.com/bob")?;
    let name = document.iri("http://xmlns.com/foaf/0.1/name")?;
    let knows = document.iri("http://xmlns.com/foaf/0.1/knows")?;
    let alice_name = document.string("Alice")?;
    let bob_name = document.string("Bob")?;

    document.add(alice, name, alice_name)?;
    document.add(alice, knows, bob)?;
    document.add(bob, name, bob_name)?;

    print!("{document}");
    Ok(())
}
