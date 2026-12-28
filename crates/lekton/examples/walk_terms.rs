//! Walks all quads and matches on the kind of each term. The order of the lines is not specified.
//!
//! ```text
//! blank node _:someone
//! IRI http://xmlns.com/foaf/0.1/name
//! literal Alice
//! ```

use lekton::{nquads, rdf::TermRef};

/// A statement with a term of each kind.
const TEXT: &str = r#"
_:someone <http://xmlns.com/foaf/0.1/name> "Alice" .
"#;

fn main() -> anyhow::Result<()> {
    let document = nquads::parse(TEXT)?;
    for quad in &document {
        for term in quad.terms() {
            match document.resolve(term) {
                Some(TermRef::Iri(iri)) => println!("IRI {iri}"),
                Some(TermRef::Blank(_)) => println!("blank node {}", term.display(&document)),
                Some(TermRef::Literal(literal)) => println!("literal {}", literal.lexical()),
                _ => println!("a kind of term this program does not know"),
            }
        }
    }
    Ok(())
}
