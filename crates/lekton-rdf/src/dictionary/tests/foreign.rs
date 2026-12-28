//! Tests of ids that are used with another dictionary, whose ids start elsewhere.

use crate::{
    BlankScope,
    Dataset,
    Dictionary,
    Document,
    LanguageTag,
    Pattern,
    Quad,
    TermErrorKind,
    dictionary::numbering::Numbering,
    iso::{IsoErrorKind, isomorphic},
    vocab::rdf,
};
use alloc::{
    format,
    string::{String, ToString},
};

/// How many terms of each kind a dictionary has here.
const TERMS: u32 = 5;

/// A document with a statement about each kind of term, whose ids start after `skipped` others.
fn document(skipped: u32) -> Document {
    let dictionary = Dictionary::with_numbering(Numbering::after(skipped));
    let mut document = Document::from_parts(dictionary, Dataset::new(), BlankScope::new()).unwrap();
    for number in 0..TERMS {
        let subject = document.blank(&format!("n{number}")).unwrap();
        let predicate = document.iri(&format!("http://e/{number}")).unwrap();
        let text = document.lang_literal(&format!("{number}"), LanguageTag::new("en").unwrap()).unwrap();
        document.add(subject, predicate, text).unwrap();
        document.add(subject, rdf::TYPE, predicate).unwrap();
    }
    document
}

/// Two documents whose ids overlap in nothing. The second one starts right behind the first one, or the other way round.
fn apart() -> [[Document; 2]; 2] {
    [[document(0), document(TERMS)], [document(TERMS), document(0)]]
}

#[test]
fn a_foreign_id_names_no_term() {
    for [here, other] in apart() {
        for id in other.iter().flat_map(Quad::terms).filter(|id| *id != rdf::TYPE) {
            assert_eq!(here.resolve(id), None);
            assert_eq!(id.display(&here).to_string(), "<unknown term>");
            assert_eq!(here.dictionary().compact([id]).unwrap().1.term(id), None);
        }
        assert_eq!(here.resolve(rdf::TYPE), other.resolve(rdf::TYPE));
    }
}

#[test]
fn a_foreign_id_adds_finds_and_removes_nothing() {
    for [mut here, other] in apart() {
        let quads: Dataset = here.iter().collect();
        for quad in &other {
            assert_eq!(here.insert(quad).unwrap_err().kind(), TermErrorKind::UnknownTerm);
            assert_eq!(here.insert_all([quad]).unwrap_err().kind(), TermErrorKind::UnknownTerm);
            let refused = here.add(quad.subject(), quad.predicate(), quad.object()).unwrap_err();
            assert_eq!((refused.kind(), refused.term()), (TermErrorKind::UnknownTerm, Some(quad.subject())));
            assert!(!here.contains(quad));
            assert!(!here.remove(quad));
            assert_eq!(here.scan(Pattern::ANY.subject(quad.subject())).next(), None);
            assert_eq!(here.remove_matching(Pattern::ANY.object(quad.object())), 0);
        }
        assert!(here.iter().eq(&quads));
    }
}

#[test]
fn a_dictionary_refuses_a_foreign_datatype_and_a_foreign_scope() {
    for [here, other] in apart() {
        let (mut dictionary, dataset, labels) = here.into_parts();
        let datatype = other.get_iri("http://e/0").unwrap();
        assert_eq!(dictionary.literal("1", datatype).unwrap_err().kind(), TermErrorKind::UnknownTerm);
        let mut foreign = other.blank_scope().clone();
        assert_eq!(dictionary.blank(&mut foreign, "n0").unwrap_err().kind(), TermErrorKind::UnknownTerm);
        assert_eq!(dictionary.get_literal("1", datatype), None);
        let refused = Document::from_parts(dictionary, dataset, foreign).unwrap_err();
        assert_eq!(refused.kind(), TermErrorKind::UnknownTerm);
        assert_eq!(labels.len(), TERMS as usize);
    }
}

/// The ids of the scope begin below those of the dictionary and end among them.
#[test]
fn a_scope_that_is_foreign_in_part_is_refused() {
    let (low, high) = (document(0), document(2));
    assert!(high.resolve(low.get_blank("n4").unwrap()).is_some());
    assert_eq!(high.resolve(low.get_blank("n0").unwrap()), None);
    let (mut dictionary, ..) = high.into_parts();
    let refused = dictionary.blank(&mut low.blank_scope().clone(), "n4").unwrap_err();
    assert_eq!((refused.kind(), refused.term()), (TermErrorKind::UnknownTerm, low.get_blank("n0")));
}

#[test]
fn a_foreign_dataset_is_neither_moved_nor_compared() {
    for [here, other] in apart() {
        let view = here.dataset().view(other.dictionary());
        let first = here.iter().flat_map(Quad::terms).find(|term| other.resolve(*term).is_none());
        assert!(first.is_some());
        assert_eq!((view.unknown_term(), here.view().unknown_term()), (first, None));
        assert_eq!(isomorphic(view, &here).unwrap_err().kind(), IsoErrorKind::UnknownTerm);
        assert_eq!(Document::new().merge(view).unwrap_err().kind(), TermErrorKind::UnknownTerm);
        let ids = Dictionary::new().merge(other.dictionary()).unwrap();
        assert_eq!(ids.dataset(here.dataset()).unwrap_err().kind(), TermErrorKind::UnknownTerm);
    }
}

/// Eight starts of 2^28 are all the same once in 2^196 runs.
#[cfg(feature = "std")]
#[test]
fn a_compacted_document_does_not_know_the_old_ids() {
    let old = document(0);
    let id = old.get_iri("http://e/0").unwrap();
    assert!((0..8).any(|_| old.compact().unwrap().0.resolve(id).is_none()));
}

/// The text of every quad in the order of iteration, and the text of the document.
fn written(document: &Document) -> (String, String) {
    let (dictionary, dataset) = (document.dictionary(), document.dataset());
    let quads = dataset.iter().map(|quad| format!("{}\n", quad.display(dictionary)));
    (quads.collect(), document.to_string())
}

#[test]
fn neither_the_text_nor_the_order_depends_on_the_start() {
    let expected = document(0);
    for skipped in [1, 1000, u32::MAX] {
        let document = document(skipped);
        assert_eq!(written(&document), written(&expected));
        assert!(isomorphic(&document, &expected).unwrap());
        assert_eq!(document.compact().unwrap().0.to_string(), expected.to_string());
    }
}
