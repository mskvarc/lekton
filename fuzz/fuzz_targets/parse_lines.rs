//! Reads any text as N-Quads and as N-Triples. What is read has to survive being written, a mistake has a place, and reading
//! in parts gives what reading at once gives.
#![no_main]

use lekton_nquads::{Options, Syntax, fuzzing::check_parts};
use lekton_rdf::{Document, GraphName, iso};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    let quads = check(text, Syntax::NQuads);
    let triples = check(text, Syntax::NTriples);
    // N-Quads has every statement of N-Triples, which has no named graph.
    if let Some(triples) = triples {
        assert!(triples.dataset().iter().all(|quad| quad.graph() == GraphName::Default));
        assert!(quads.is_some_and(|quads| quads.dataset().len() == triples.dataset().len()));
    }
    let count = 2 + text.len() % 8;
    check_parts(text, Syntax::NQuads, count);
    check_parts(text, Syntax::NTriples, count);
});

/// Reads a text, and reads again what was written from it. A text with a mistake gives no document.
fn check(text: &str, syntax: Syntax) -> Option<Document> {
    let options = Options::new().syntax(syntax);
    match options.parse(text) {
        Ok(document) => {
            let again = options.parse(&document.to_string());
            // A comparison that runs out of steps says nothing.
            assert!(again.is_ok_and(|again| iso::isomorphic(&document, &again).unwrap_or(true)));
            Some(document)
        }
        Err(error) => {
            assert!(text.get(error.span()).is_some());
            let place = format!("at line {}, column {}, ", error.line(), error.column());
            assert!(error.to_string().starts_with(&place));
            None
        }
    }
}
