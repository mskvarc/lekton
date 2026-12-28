//! Tests with quads that break the position rule of RDF, which the writer does not know.

use crate::{Dataset, Dictionary, GraphName, Quad, vocab::xsd};
use alloc::{format, string::ToString};

#[test]
fn any_term_is_written_in_any_position() {
    let mut dictionary = Dictionary::new();
    let terms = [
        dictionary.iri("http://e/a").unwrap(),
        dictionary.fresh_blank().unwrap(),
        dictionary.literal("\"", xsd::STRING).unwrap(),
    ];
    let texts = ["<http://e/a>", "_:b0", r#""\"""#];
    for (subject, subject_text) in terms.into_iter().zip(texts) {
        for (predicate, predicate_text) in terms.into_iter().zip(texts) {
            for (graph, graph_text) in terms.into_iter().zip(texts) {
                let quad = Quad::from_checked(subject, predicate, subject, GraphName::Named(graph));
                let line = format!("{subject_text} {predicate_text} {subject_text} {graph_text} .");
                assert_eq!(quad.display(&dictionary).to_string(), line);
                let dataset = Dataset::from_iter([quad]);
                assert_eq!(dataset.view(&dictionary).to_string(), format!("{line}\n"));
            }
        }
    }
}
