//! How do I load several files into one document?
//!
//! You need this when each source has a file of its own and you want to search all of them together. Parse each file and add
//! it with `merge`. If a file has a mistake, put its name in front of the error, because the error only knows the line and
//! the column.
//!
//! Don't join the texts first. Most programs count their blank nodes from the start, so nearly every file has a `_:b0`. In
//! one text, these are the same node, and the two offers below become one offer with two prices.

use lekton::{
    nquads,
    rdf::{Document, Pattern},
};
use std::error::Error;

/// The names and the texts of two files. In your program, `fs::read_to_string` gives you the text.
const FILES: [(&str, &str); 2] = [
    ("shop-a.nq", "_:b0 <https://schema.org/price> \"19.90\" .\n"),
    ("shop-b.nq", "_:b0 <https://schema.org/price> \"17.50\" .\n"),
];

/// Puts the statements of all files into one document.
fn load(files: &[(&str, &str)]) -> Result<Document, Box<dyn Error>> {
    let mut all = Document::new();
    for (name, text) in files {
        let document = nquads::parse(text).map_err(|error| format!("{name}:{}:{}: {}", error.line(), error.column(), error.message()))?;
        all.merge(&document)?;
    }
    Ok(all)
}

fn main() -> Result<(), Box<dyn Error>> {
    let offers = load(&FILES)?;
    assert_eq!(offers.subjects(Pattern::ANY).count(), 2);
    print!("{offers}");

    let error = load(&[("shop-c.nq", "_:b0 <price> \"15.00\" .")]).err().ok_or("the file has a mistake")?;
    assert!(error.to_string().starts_with("shop-c.nq:1:6: "));

    let joined: String = FILES.iter().map(|(_, text)| *text).collect();
    assert_eq!(nquads::parse(&joined)?.subjects(Pattern::ANY).count(), 1);
    Ok(())
}
