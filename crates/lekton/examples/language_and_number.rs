//! Adds a text with a language tag and a whole number, and reads both back.
//!
//! ```text
//! "Ljubljana" in sl
//! 295504 people
//! ```

use lekton::rdf::{Document, LanguageTag, TermRef, vocab};

fn main() -> anyhow::Result<()> {
    let mut document = Document::new();
    let name = document.lang_literal("Ljubljana", LanguageTag::new("sl")?)?;
    let population = document.integer(295_504)?;

    for term in [name, population] {
        let Some(TermRef::Literal(literal)) = document.resolve(term) else {
            continue;
        };
        if let Some(language) = literal.language() {
            println!("{:?} in {language}", literal.lexical());
        } else if literal.datatype() == vocab::xsd::INTEGER {
            let people: u64 = literal.lexical().parse()?;
            println!("{people} people");
        }
    }
    Ok(())
}
