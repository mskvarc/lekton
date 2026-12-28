//! Parses N-Quads and prints how many triples each graph has.
//!
//! ```text
//! the default graph: 1
//! <http://example.com/friends>: 2
//! ```

use lekton::{nquads, rdf::GraphName};

/// One statement in the default graph and two in a named one.
const TEXT: &str = r#"
<http://example.com/alice> <http://xmlns.com/foaf/0.1/name> "Alice" .
<http://example.com/alice> <http://xmlns.com/foaf/0.1/knows> <http://example.com/bob> <http://example.com/friends> .
<http://example.com/bob> <http://xmlns.com/foaf/0.1/knows> <http://example.com/alice> <http://example.com/friends> .
"#;

fn main() -> anyhow::Result<()> {
    let document = nquads::parse(TEXT)?;
    for graph in document.graphs() {
        match graph.name() {
            GraphName::Default => println!("the default graph: {}", graph.len()),
            GraphName::Named(name) => println!("{}: {}", name.display(&document), graph.len()),
        }
    }
    Ok(())
}
