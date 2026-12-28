//! Writes statements in the source as N-Triples and N-Quads do, which suits tests and small documents. The order of the lines
//! is not specified.
//!
//! ```text
//! _:alice <http://xmlns.com/foaf/0.1/knows> <http://example.com/bob> .
//! _:alice <http://xmlns.com/foaf/0.1/name> "Alicja"@pl .
//! <http://example.com/bob> <http://xmlns.com/foaf/0.1/age> "42"^^<http://www.w3.org/2001/XMLSchema#integer> <http://example.com/people> .
//! ```
//!
//! An IRI with a mistake, or a literal as the subject, does not compile.

use lekton::rdf::{Document, quad, triple};

fn main() -> anyhow::Result<()> {
    let mut document = Document::new();
    let knows = triple!(&mut document; _:alice <"http://xmlns.com/foaf/0.1/knows"> <"http://example.com/bob">)?;
    let name = triple!(&mut document; _:alice <"http://xmlns.com/foaf/0.1/name"> "Alicja"@pl)?;
    let age = quad!(
        &mut document;
        <"http://example.com/bob"> <"http://xmlns.com/foaf/0.1/age"> "42"^^<"http://www.w3.org/2001/XMLSchema#integer">
        <"http://example.com/people">
    )?;

    document.insert_all([knows, name])?;
    document.insert(age)?;
    print!("{document}");
    Ok(())
}
