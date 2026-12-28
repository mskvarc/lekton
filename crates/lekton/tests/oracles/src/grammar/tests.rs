//! The grammars against the examples of their standards and against the edges of their rules.

use crate::grammar::{Format, Grammar, Object, Refusal, Statement};

/// An IRI.
fn iri(text: &str) -> Object {
    Object::Iri(text.to_owned())
}

/// The grammar of N-Quads.
fn n_quads() -> Grammar {
    Grammar::read(Format::NQuads).unwrap()
}

#[test]
fn a_statement_gives_its_terms_without_escapes() {
    let text = "<http://e.x/\\u00E9> <p>\t\"a\\tb\\\"\\U0001F600\"^^<d> _:g.1. # a comment";
    let literal = Object::Literal {
        lexical: "a\tb\"\u{1F600}".to_owned(),
        datatype: Some("d".to_owned()),
        tag: None,
    };
    let terms = vec![iri("http://e.x/\u{E9}"), iri("p"), literal, Object::Blank("g.1".to_owned())];
    assert_eq!(n_quads().statements(text), Ok(vec![Statement::Terms(terms)]));
    let tagged = Object::Literal {
        lexical: String::new(),
        datatype: None,
        tag: Some("en-GB".to_owned()),
    };
    let terms = vec![iri("s"), iri("p"), tagged];
    assert_eq!(n_quads().statements("<s><p>\"\"@en-GB."), Ok(vec![Statement::Terms(terms)]));
}

#[test]
fn lines_can_be_empty_or_hold_only_a_comment() {
    let grammar = n_quads();
    for (text, count) in [("", 0), (" \t", 0), ("\n\n", 0), ("# c", 0), ("#c\n \n<s><p><o>.\r\n\t#c\r<s><p><o>.\n\n", 2)] {
        assert_eq!(grammar.statements(text).map(|statements| statements.len()), Ok(count), "{text:?}");
    }
}

#[test]
fn a_text_outside_the_language_is_refused() {
    let grammar = n_quads();
    for (text, refusal) in [
        ("<s> <p> <o>", Refusal::NoDocument),
        ("<s> <p> <o> . <s> <p> <o> .", Refusal::NoDocument),
        ("\"s\" <p> <o> .", Refusal::NoDocument),
        ("<s> _:p <o> .", Refusal::NoDocument),
        ("<s> <p> <o> \"g\" .", Refusal::NoDocument),
        ("<s> <p q> <o> .", Refusal::NoTerminal(4)),
        ("<s> <p> \"a\nb\" .", Refusal::NoTerminal(8)),
        ("<s> <p> \"\\x\" .", Refusal::NoTerminal(8)),
        ("<s> <p> _:a:b .", Refusal::NoTerminal(11)),
        ("<s> <p> \"\"@en-. ", Refusal::NoTerminal(13)),
        ("\u{FEFF}<s> <p> <o> .", Refusal::NoTerminal(0)),
    ] {
        assert_eq!(grammar.statements(text), Err(refusal), "{text}");
    }
}

#[test]
fn an_escape_of_a_surrogate_is_in_the_language_and_names_no_character() {
    assert_eq!(n_quads().statements("<s> <p> \"\\uD800\" ."), Ok(vec![Statement::NoCharacter]));
}

#[test]
fn only_n_quads_has_a_graph_name() {
    let text = "<s> <p> <o> <g> .";
    assert_eq!(n_quads().statements(text).map(|statements| statements.len()), Ok(1));
    assert_eq!(Grammar::read(Format::NTriples).unwrap().statements(text), Err(Refusal::NoDocument));
}

#[test]
fn the_boundaries_hold_the_ends_of_the_ranges_and_their_neighbours() {
    let boundaries = n_quads().boundaries();
    for character in [
        '\0',
        '\u{20}',
        '!',
        'A',
        '@',
        'Z',
        '[',
        '\u{BF}',
        '\u{C0}',
        '\u{D7}',
        '\u{37E}',
        '\u{D7FF}',
        '\u{EFFFF}',
        '\u{F0000}',
    ] {
        assert!(boundaries.contains(&character), "{character:?}");
    }
    assert!(boundaries.is_sorted() && boundaries.len() < 150, "{}", boundaries.len());
}
