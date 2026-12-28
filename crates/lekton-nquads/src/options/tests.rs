//! What each setting changes.

use crate::{Options, ParseErrorKind, Syntax, parse};
use lekton_rdf::{Dictionary, Indexes};
use std::{string::ToString, vec::Vec};

#[test]
fn a_document_has_the_quads_the_labels_and_the_orders() {
    let text = "_:a <http://e.x/p> _:b .\n_:a <http://e.x/p> _:b .\n_:b <http://e.x/p> \"c\" .";
    let indexes = Indexes::SPOG | Indexes::GSPO;
    let document = Options::new().syntax(Syntax::NTriples).indexes(indexes).parse(text).unwrap();
    assert_eq!(document.dataset().len(), 2);
    assert_eq!(document.dataset().indexes(), indexes);
    let labels: Vec<&str> = document.blank_scope().iter().map(|(_, label)| label).collect();
    assert_eq!(labels, ["a", "b"]);
}

#[test]
fn a_text_without_statements_is_an_empty_document() {
    for text in ["", "\n", "# nothing"] {
        let document = parse(text).unwrap();
        assert!(document.dataset().is_empty() && document.dictionary().is_empty());
    }
}

#[test]
fn two_texts_share_a_dictionary_and_no_blank_node() {
    let mut dictionary = Dictionary::new();
    let text = "_:a <http://e.x/p> \"b\" _:g .";
    let options = Options::new();
    let first = options.parse_into(text, &mut dictionary).unwrap();
    let second = options.parse_into(text, &mut dictionary).unwrap();
    assert_eq!(first.view(&dictionary).to_string(), "_:b0 <http://e.x/p> \"b\" _:b1 .\n");
    assert_eq!(second.view(&dictionary).to_string(), "_:b2 <http://e.x/p> \"b\" _:b3 .\n");
}

#[test]
fn a_mistake_leaves_no_dataset() {
    let mut dictionary = Dictionary::new();
    let text = "_:a <http://e.x/p> \"b\" .\n_:a <http://e.x/q> .";
    let options = Options::new();
    let error = options.parse_into(text, &mut dictionary).unwrap_err();
    assert_eq!((error.kind(), error.line(), error.column()), (ParseErrorKind::UnexpectedToken, 2, 20));
    assert!(dictionary.get_iri("http://e.x/q").is_some());
}
