//! Tests of what an error keeps and shows.

use crate::{BlankScope, Dictionary, GraphName, LanguageTag, Quad, TermError, TermErrorKind, TermId, TermKind, error::term::defect::Grammar, vocab::rdf};
use alloc::{format, string::ToString};
use core::error::Error;

#[test]
fn a_long_text_is_kept_whole_and_the_message_shows_its_start() {
    let text = "\u{20AC}".repeat(101);
    let error = TermError::invalid(Grammar::LanguageTag, &text, 300);
    assert_eq!((error.input(), error.offset()), (Some(text.as_str()), Some(300)));
    let start = "\u{20AC}".repeat(100);
    let expected = format!("\"{start}\"... is not a well-formed language tag, what starts at byte 300 of it does not fit");
    assert_eq!(error.to_string(), expected);
    let whole = TermError::invalid(Grammar::LanguageTag, &start, 0).to_string();
    assert!(whole.starts_with(&format!("\"{start}\" is not")));
}

#[test]
fn debug_shows_the_parts_and_only_the_start_of_a_long_text() {
    let term = TermId::new(TermKind::Blank, 3).unwrap();
    let error = TermError::not_a_datatype(term);
    let expected = format!("TermError {{ kind: NotADatatype, term: Some({term:?}), message: {:?} }}", error.to_string());
    assert_eq!(format!("{error:?}"), expected);
    let error = TermError::invalid(Grammar::Iri, &"a".repeat(100_000), 0);
    assert!(format!("{error:?}").len() < 500);
}

#[test]
fn the_message_escapes_the_text() {
    let error = TermError::invalid(Grammar::LanguageTag, "e\n", 1);
    assert_eq!(
        error.to_string(),
        "\"e\\n\" is not a well-formed language tag, what starts at byte 1 of it does not fit"
    );
}

#[test]
fn the_error_of_a_position_keeps_its_message() {
    let refused = Quad::new(TermId::new(TermKind::Literal, 0).unwrap(), rdf::TYPE, rdf::LIST, GraphName::Default).unwrap_err();
    let error = TermError::from(refused);
    assert_eq!(error.kind(), TermErrorKind::InvalidPosition);
    assert_eq!((error.input(), error.offset(), error.term()), (None, None, None));
    assert_eq!(error.position_error(), Some(refused));
    assert_eq!(error.to_string(), refused.to_string());
    assert!(error.source().is_none());
}

#[test]
fn every_message_says_what_is_wrong_and_what_is_allowed() {
    let term = TermId::new(TermKind::Blank, 3).unwrap();
    let messages = [
        (
            TermError::invalid(Grammar::Iri, "a:b c", 3),
            "\"a:b c\" is not a valid IRI, what starts at byte 3 of it does not fit",
        ),
        (
            TermError::invalid(Grammar::IriScheme, "a", 0),
            "\"a\" has no scheme, which every IRI begins with",
        ),
        (
            TermError::invalid(Grammar::BlankLabel, "a b", 1),
            "\"a b\" is not a blank node label, what starts at byte 1 of it does not fit",
        ),
        (
            TermError::reserved_datatype(rdf::LANG_STRING),
            "the datatype is reserved for literals that have a language tag",
        ),
        (TermError::not_a_datatype(term), "a datatype is an IRI, and a blank node was given"),
        (
            TermError::unknown(term),
            "a blank node is not in the dictionary, so its id comes from another document or dictionary, whose terms `merge` takes over",
        ),
        (TermError::capacity(), "the dictionary has no room for another term"),
    ];
    for (error, message) in messages {
        assert_eq!(error.to_string(), message);
        assert!(error.source().is_none());
        assert_eq!(error.position_error(), None);
    }
}

#[test]
fn a_text_that_is_given_as_n_quads_spells_it_gets_a_hint() {
    let iris = ["<http://example.com/a>", "<alice>", "<"].map(|text| (Dictionary::new().iri(text), "a valid IRI", "angle brackets"));
    let labels = ["_:b0", "_:", "_:a b"].map(|text| {
        let refused = Dictionary::new().blank(&mut BlankScope::new(), text);
        (refused, "a blank node label", "the \"_:\" in front")
    });
    for (refused, expected, notation) in iris.into_iter().chain(labels) {
        let error = refused.unwrap_err();
        let message = format!("{:?} is not {expected}, which is given without {notation}", error.input().unwrap());
        assert_eq!(error.to_string(), message);
    }
    assert_eq!(
        LanguageTag::new("@en").unwrap_err().to_string(),
        "\"@en\" is not a well-formed language tag, which is given without the \"@\" in front"
    );
}

#[test]
fn an_iri_without_a_scheme_is_told_from_one_with_a_mistake() {
    for relative in ["", "alice", "/alice", "#alice", ":alice"] {
        let error = Dictionary::new().iri(relative).unwrap_err();
        assert_eq!(error.to_string(), format!("{relative:?} has no scheme, which every IRI begins with"));
    }
    assert_eq!(
        Dictionary::new().iri("http://e/%zz").unwrap_err().to_string(),
        "\"http://e/%zz\" is not a valid IRI, what starts at byte 9 of it does not fit"
    );
}

#[test]
fn a_text_that_ends_too_early_is_not_said_to_go_on() {
    let messages = [
        (
            LanguageTag::new("en-").unwrap_err(),
            "\"en-\" is not a well-formed language tag, it ends too early",
        ),
        (LanguageTag::new("").unwrap_err(), "\"\" is not a well-formed language tag, it ends too early"),
        (
            Dictionary::new().blank(&mut BlankScope::new(), "").unwrap_err(),
            "\"\" is not a blank node label, it ends too early",
        ),
        (
            Dictionary::new().blank(&mut BlankScope::new(), "a.").unwrap_err(),
            "\"a.\" is not a blank node label, what starts at byte 1 of it does not fit",
        ),
    ];
    for (error, message) in messages {
        assert_eq!(error.to_string(), message);
    }
}
