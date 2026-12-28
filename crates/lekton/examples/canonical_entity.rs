//! Builds one NGSI-LD entity with eight attributes in code, and prints the hash of its canonical form as 64 hexadecimal
//! digits.
//!
//! Each attribute is a blank node with a type and a value, so the entity has 25 triples.
//!
//! ```text
//! 25 triples
//! fc1d4e416bf5df83397590adb1682f7a1649d006a01ca79d6a112120551b9a04
//! ```

use lekton::{
    canon,
    rdf::{Document, TermId, Triple, vocab},
};

/// Adds a property of an entity with its value.
fn add_property(document: &mut Document, entity: TermId, name: &str, value: TermId) -> anyhow::Result<()> {
    let property = document.iri("https://uri.etsi.org/ngsi-ld/Property")?;
    let has_value = document.iri("https://uri.etsi.org/ngsi-ld/hasValue")?;
    let name = document.iri(name)?;
    let attribute = document.fresh_blank()?;
    document.insert_all([
        Triple::new(entity, name, attribute)?,
        Triple::new(attribute, vocab::rdf::TYPE, property)?,
        Triple::new(attribute, has_value, value)?,
    ])?;
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let mut document = Document::new();
    let room = document.iri("urn:ngsi-ld:Room:101")?;
    let room_type = document.iri("https://example.com/Room")?;
    document.add(room, vocab::rdf::TYPE, room_type)?;

    for (name, lexical, datatype) in [
        ("https://example.com/name", "Library", vocab::xsd::STRING),
        ("https://example.com/floor", "1", vocab::xsd::INTEGER),
        ("https://example.com/area", "84.5", vocab::xsd::DECIMAL),
        ("https://example.com/temperature", "21.5", vocab::xsd::DECIMAL),
        ("https://example.com/humidity", "0.41", vocab::xsd::DECIMAL),
        ("https://example.com/occupied", "true", vocab::xsd::BOOLEAN),
        ("https://example.com/seats", "32", vocab::xsd::INTEGER),
        ("https://example.com/cleanedAt", "2026-05-04T06:30:00Z", vocab::xsd::DATE_TIME),
    ] {
        let value = document.literal(lexical, datatype)?;
        add_property(&mut document, room, name, value)?;
    }

    println!("{} triples", document.len());
    println!("{}", canon::canonicalize(&document)?.hash());
    Ok(())
}
