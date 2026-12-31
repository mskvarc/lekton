//! How do I show a name in the language of the reader?
//!
//! In RDF, a text can have a language tag, and a property can have one text for each language. Go through the languages that
//! the reader understands, the best one first, and take the first text that has one of them.
//!
//! Don't look for such a text with `get_string`. `"Desk lamp"` and `"Desk lamp"@en` are different terms, and `get_string`
//! only finds the first. Compare the `LanguageTag` itself, which ignores upper and lower case. A document keeps
//! its tags in lowercase, so `as_str() == "de-AT"` is never true for them.

use lekton::{
    nquads,
    rdf::{Document, Pattern},
};
use std::error::Error;

/// A lamp with a name in three languages.
const PRODUCT: &str = r#"
<http://example.org/lamp> <https://schema.org/name> "Desk lamp"@en .
<http://example.org/lamp> <https://schema.org/name> "Schreibtischlampe"@de .
<http://example.org/lamp> <https://schema.org/name> "Schreibtischleuchte"@de-AT .
"#;

/// The name of a product in the first of these languages that it has.
fn name<'a>(products: &'a Document, product: &str, languages: &[&str]) -> Option<&'a str> {
    let names = Pattern::ANY
        .subject(products.get_iri(product)?)
        .predicate(products.get_iri("https://schema.org/name")?);
    for wanted in languages {
        for name in products.objects(names) {
            let name = products.resolve(name)?.as_literal()?;
            if name.language().is_some_and(|language| language == *wanted) {
                return Some(name.lexical());
            }
        }
    }
    None
}

fn main() -> Result<(), Box<dyn Error>> {
    let products = nquads::parse(PRODUCT)?;
    let lamp = "http://example.org/lamp";
    assert_eq!(name(&products, lamp, &["de-AT", "de", "en"]), Some("Schreibtischleuchte"));
    assert_eq!(name(&products, lamp, &["fr", "en"]), Some("Desk lamp"));
    assert_eq!(name(&products, lamp, &["fr"]), None);

    assert_eq!(products.get_string("Desk lamp"), None);
    Ok(())
}
