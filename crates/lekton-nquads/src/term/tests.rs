//! The terms of the grammar.

use crate::{
    cursor::Cursor,
    error::{
        Fault,
        defect::{Defect, Expected, Found, Rdf12Syntax},
    },
    term::{Literal, Suffix, Term, read_term},
};
use lekton_rdf::TermErrorKind;
use std::format;

/// Reads the term at the start of a text, where any term is allowed.
fn read(text: &str) -> Result<(Term<'_>, &str), Fault> {
    let mut cursor = Cursor::new(text);
    read_term(&mut cursor, Expected::Object).map(|term| (term, cursor.rest()))
}

/// The fault of the term at the start of a text.
fn fault(text: &str, expected: Expected) -> Fault {
    match read_term(&mut Cursor::new(text), expected) {
        Err(fault) => fault,
        Ok(_) => panic!("{text} is a term"),
    }
}

/// The lexical form and the suffix of a literal.
fn literal(text: &str) -> Literal<'_> {
    match read(text) {
        Ok((Term::Literal(literal), "")) => literal,
        Ok(_) => panic!("{text} is more or less than a literal"),
        Err(fault) => panic!("{text}: {fault:?}"),
    }
}

#[test]
fn an_iri_ends_at_its_bracket() {
    assert!(matches!(read("<http://example.com/a><b>"), Ok((Term::Iri(iri), "<b>")) if iri == "http://example.com/a"));
}

#[test]
fn a_blank_node_label_leaves_the_dot_of_the_statement() {
    for (text, label, rest) in [
        ("_:a .", "a", " ."),
        ("_:a.", "a", "."),
        ("_:a..b..", "a..b", ".."),
        ("_:0<b>", "0", "<b>"),
        ("_:a-\"b\"", "a-", "\"b\""),
        ("_:_:", "_", ":"),
        ("_:é#", "é", "#"),
    ] {
        if rest == ":" {
            assert_eq!(fault(text, Expected::Subject), Fault::new(Defect::ColonInBlankLabel, 3..4));
        } else {
            assert!(matches!(read(text), Ok((Term::Blank(read), left)) if read == label && left == rest), "{text}");
        }
    }
}

#[test]
fn a_blank_node_needs_a_label() {
    for text in ["_:", "_: a", "_::a", "_:.a", "_:-a", "_:\n", "_:`"] {
        assert_eq!(fault(text, Expected::Subject), Fault::new(Defect::NoBlankLabel, 0..2), "{text:?}");
    }
}

#[test]
fn a_literal_has_a_language_a_datatype_or_neither() {
    assert!(matches!(literal(r#""a""#).suffix, Suffix::None));
    assert!(matches!(literal(r#""a"@en-GB"#).suffix, Suffix::Language(tag) if tag.as_str() == "en-GB"));
    assert!(matches!(literal(r#""a"^^<b>"#).suffix, Suffix::Datatype { iri, span } if iri == "b" && span == (5..8)));
}

#[test]
fn a_language_tag_ends_at_the_first_other_character() {
    for (text, left) in [(r#""a"@en ."#, " ."), (r#""a"@en."#, "."), (r#""a"@en<g>"#, "<g>"), (r#""a"@es-419_:g"#, "_:g")] {
        assert!(matches!(read(text), Ok((Term::Literal(_), rest)) if rest == left), "{text}");
    }
}

#[test]
fn a_language_tag_has_to_follow_the_at_sign() {
    for text in [r#""a"@"#, r#""a"@ ."#, r#""a"@."#, "\"a\"@\n", r#""a"@<g>"#, "\"a\"@\u{e9}", r#""a"@ en"#] {
        assert_eq!(fault(text, Expected::Object), Fault::new(Defect::NoLanguageTag, 3..4), "{text:?}");
    }
}

#[test]
fn a_language_tag_has_to_be_well_formed() {
    for tag in ["1", "-en", "en-", "en-abcdefghi", "abcdefghi", "en--", "en--1", "--ltr", "en--ltr-x"] {
        let fault = fault(&format!("\"a\"@{tag} ."), Expected::Object);
        assert_eq!(fault.span, 3..4 + tag.len(), "{tag}");
        assert!(
            matches!(&fault.defect, Defect::Term(error) if error.kind() == TermErrorKind::InvalidLanguageTag),
            "{tag}: {:?}",
            fault.defect
        );
    }
}

#[test]
fn blanks_can_stand_between_the_parts_of_a_literal() {
    assert!(matches!(literal("\"a\" \t@en").suffix, Suffix::Language(tag) if tag.as_str() == "en"));
    for (text, datatype) in [(r#""a" ^^<b>"#, 6..9), (r#""a"^^ <b>"#, 6..9), ("\"a\" \t^^ \t<b>", 9..12)] {
        assert!(
            matches!(literal(text).suffix, Suffix::Datatype { iri, span } if iri == "b" && span == datatype),
            "{text}"
        );
    }
}

#[test]
fn blanks_after_a_literal_are_not_part_of_it() {
    for (text, left) in [(r#""a" ."#, " ."), (r#""a"  <b>"#, "  <b>"), (r#""a"@en ."#, " ."), ("\"a\" ", " ")] {
        assert!(matches!(read(text), Ok((Term::Literal(_), rest)) if rest == left), "{text}");
    }
}

#[test]
fn a_datatype_follows_two_carets() {
    for (text, expected, found, span) in [
        (r#""a"^<b>"#, Expected::SecondCaret, Found::Character('<'), 4..5),
        (r#""a"^"#, Expected::SecondCaret, Found::LineEnd, 4..4),
        (r#""a"^ ^<b>"#, Expected::SecondCaret, Found::Character(' '), 4..5),
        (r#""a" ^^ @en"#, Expected::Datatype, Found::Character('@'), 7..8),
        (r#""a"^^_:b"#, Expected::Datatype, Found::Character('_'), 5..6),
        (r#""a"^^xsd:string"#, Expected::Datatype, Found::Character('x'), 5..6),
        ("\"a\"^^\n", Expected::Datatype, Found::LineEnd, 5..5),
    ] {
        assert_eq!(
            fault(text, Expected::Object),
            Fault::new(Defect::Unexpected { expected, found }, span),
            "{text}"
        );
    }
}

#[test]
fn each_position_refuses_the_terms_that_the_grammar_leaves_out() {
    let blank = |expected| {
        Fault::new(
            Defect::Unexpected {
                expected,
                found: Found::BlankNode,
            },
            0..3,
        )
    };
    let literal = |expected| {
        Fault::new(
            Defect::Unexpected {
                expected,
                found: Found::Literal,
            },
            0..6,
        )
    };
    assert_eq!(fault("_:a .", Expected::Predicate), blank(Expected::Predicate));
    for expected in [Expected::Subject, Expected::Predicate, Expected::GraphName] {
        assert_eq!(fault("\"a\"@en .", expected), literal(expected));
    }
}

#[test]
fn other_characters_begin_no_term() {
    for (text, character) in [
        (".", '.'),
        ("1.0", '1'),
        ("true", 't'),
        ("@prefix", '@'),
        ("'a'", '\''),
        ("_a", '_'),
        ("é", 'é'),
        ("\u{FEFF}<a>", '\u{FEFF}'),
        (">", '>'),
    ] {
        let expected = Expected::Object;
        let found = Found::Character(character);
        assert_eq!(
            fault(text, expected),
            Fault::new(Defect::Unexpected { expected, found }, 0..character.len_utf8())
        );
    }
    for text in ["", "\n", "\r\n", "# a comment"] {
        let (expected, found) = (Expected::Object, Found::LineEnd);
        assert_eq!(fault(text, expected), Fault::new(Defect::Unexpected { expected, found }, 0..0));
    }
}

#[test]
fn syntax_of_rdf_1_2_is_recognised() {
    for (text, syntax, span) in [
        ("<<( _:a <b> _:c )>>", Rdf12Syntax::TripleTerm, 0..3),
        (r#""a"@en--ltr"#, Rdf12Syntax::BaseDirection, 3..11),
        (r#""a"@en-GB--RTL ."#, Rdf12Syntax::BaseDirection, 3..14),
    ] {
        assert_eq!(fault(text, Expected::Object), Fault::new(Defect::Rdf12(syntax), span), "{text}");
    }
    assert_eq!(fault("<< _:a <b> _:c >>", Expected::Subject), Fault::new(Defect::IriCharacter('<'), 1..2));
}
