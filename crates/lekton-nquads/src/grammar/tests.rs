//! Whole statements.

use crate::{Options, ParseErrorKind, Syntax, statements_in};
use core::{cell::Cell, ops::Range};
use lekton_rdf::{BlankScope, Dictionary};
use std::{format, string::String, thread_local, vec::Vec};

thread_local! {
    /// The number of terms that were read on this thread, without those that were taken from the statement before.
    pub(super) static READS: Cell<usize> = const { Cell::new(0) };
}

/// Both syntaxes.
const BOTH: [Syntax; 2] = [Syntax::NTriples, Syntax::NQuads];

/// Each statement of a text in its canonical spelling, with the labels of the text.
fn lines(text: &str, syntax: Syntax) -> Result<Vec<String>, (ParseErrorKind, Range<usize>)> {
    let mut dictionary = Dictionary::new();
    let mut statements = Options::new().syntax(syntax).statements(text, &mut dictionary);
    let quads: Vec<_> = statements
        .by_ref()
        .map(|statement| statement.map(|statement| statement.quad()))
        .collect::<Result<_, _>>()
        .map_err(|error| (error.kind(), error.span()))?;
    let labels = statements.into_blank_scope();
    let line = |quad: &lekton_rdf::Quad| {
        let quad = quad.display_with(&dictionary, |node| labels.label(node));
        format!("{quad}")
    };
    Ok(quads.iter().map(line).collect())
}

/// Checks the kind and the bytes of the mistake in a text.
fn assert_fault(text: &str, syntax: Syntax, kind: ParseErrorKind, fault: &str) {
    let (found, span) = lines(text, syntax).unwrap_err();
    assert_eq!((found, text.get(span)), (kind, Some(fault)), "{text:?}");
}

#[test]
fn a_statement_of_both_syntaxes_has_three_terms() {
    for syntax in BOTH {
        for text in [
            r#"<http://e.x/s> <http://e.x/p> "o" ."#,
            r#"<http://e.x/s><http://e.x/p>"o"."#,
            "\t <http://e.x/s>\t \t<http://e.x/p>  \"o\"\t.\t ",
            "<http://e.x/s> <http://e.x/p> \"o\"^^<http://www.w3.org/2001/XMLSchema#string> . # a comment",
            "# one\n\n<http://e.x/s> <http://e.x/p> \"o\" .#two\n#three",
        ] {
            assert_eq!(lines(text, syntax).unwrap(), [r#"<http://e.x/s> <http://e.x/p> "o" ."#], "{text:?}");
        }
    }
}

#[test]
fn a_statement_of_n_quads_can_have_a_graph_name() {
    for (text, line) in [
        ("_:s <http://e.x/p> _:o <http://e.x/g> .", "_:s <http://e.x/p> _:o <http://e.x/g> ."),
        ("_:s<http://e.x/p>_:o<http://e.x/g>.", "_:s <http://e.x/p> _:o <http://e.x/g> ."),
        ("_:s <http://e.x/p> _:o _:g.", "_:s <http://e.x/p> _:o _:g ."),
        ("_:s <http://e.x/p> \"o\"@en-GB _:s .", "_:s <http://e.x/p> \"o\"@en-gb _:s ."),
    ] {
        assert_eq!(lines(text, Syntax::NQuads).unwrap(), [line], "{text}");
    }
}

#[test]
fn n_triples_refuses_a_fourth_term() {
    for (text, fault) in [
        ("_:s <http://e.x/p> _:o <http://e.x/g> .", "<http://e.x/g>"),
        ("_:s <http://e.x/p> _:o _:g .", "_:g"),
        ("_:s <http://e.x/p> _:o \"g\" .", "\"g\""),
        ("_:s <http://e.x/p> \"o\" \"g\"@en.", "\"g\"@en"),
        ("_:s <http://e.x/p> _:o \"g\" ^^ <http://e.x/d> .", "\"g\" ^^ <http://e.x/d>"),
    ] {
        assert_fault(text, Syntax::NTriples, ParseErrorKind::GraphName, fault);
    }
    assert_fault("_:s <http://e.x/p> _:o \"g\" .", Syntax::NQuads, ParseErrorKind::InvalidPosition, "\"g\"");
}

#[test]
fn a_broken_fourth_term_is_refused_for_what_is_wrong_with_it() {
    for (text, kind, fault) in [
        ("_:s <http://e.x/p> _:o <g .", ParseErrorKind::InvalidIri, " "),
        ("_:s <http://e.x/p> _:o \"g .", ParseErrorKind::Unterminated, "\"g ."),
        ("_:s <http://e.x/p> _:o _:- .", ParseErrorKind::InvalidBlankLabel, "_:"),
        ("_:s <http://e.x/p> _:o _ .", ParseErrorKind::UnexpectedToken, "_"),
        ("_:s <http://e.x/p> _:o <<( .", ParseErrorKind::Rdf12Syntax, "<<("),
    ] {
        for syntax in BOTH {
            assert_fault(text, syntax, kind, fault);
        }
    }
}

#[test]
fn a_line_holds_one_statement() {
    let one = "_:s <http://e.x/p> _:o .";
    for syntax in BOTH {
        for line_break in ["\n", "\r", "\r\n", "\n\r", "\n\n", " \n\t# comment\r\n "] {
            let text = format!("{one}{line_break}{one}");
            assert_eq!(lines(&text, syntax).unwrap(), [one, one], "{text:?}");
        }
        assert_fault(&format!("{one} {one}"), syntax, ParseErrorKind::UnexpectedToken, "_");
        assert_fault(&format!("{one}."), syntax, ParseErrorKind::UnexpectedToken, ".");
    }
}

#[test]
fn a_statement_ends_with_a_dot_on_its_line() {
    for syntax in BOTH {
        for text in [
            "_:s <http://e.x/p> _:o",
            "_:s <http://e.x/p> _:o \n.",
            "_:s <http://e.x/p> _:o # .",
            "_:s <http://e.x/p> _:o\r\n_:s <http://e.x/p> _:o .",
        ] {
            assert_fault(text, syntax, ParseErrorKind::MissingDot, "");
        }
        assert_fault("_:s <http://e.x/p> _:o, _:b .", syntax, ParseErrorKind::UnexpectedToken, ",");
    }
    assert_fault("_:s <http://e.x/p> _:o _:g", Syntax::NQuads, ParseErrorKind::MissingDot, "");
    assert_fault("_:s <http://e.x/p> _:o _:g _:h .", Syntax::NQuads, ParseErrorKind::UnexpectedToken, "_");
}

#[test]
fn a_missing_term_is_noticed_where_it_belongs() {
    for syntax in BOTH {
        for (text, fault) in [
            (".", "."),
            ("<http://e.x/s> .", "."),
            ("<http://e.x/s> <http://e.x/p> .", "."),
            ("<http://e.x/s>", ""),
            ("<http://e.x/s>\n<http://e.x/p>", ""),
            ("<http://e.x/s> <http://e.x/p> # comment", ""),
        ] {
            assert_fault(text, syntax, ParseErrorKind::UnexpectedToken, fault);
        }
    }
}

#[test]
fn the_dictionary_checks_the_terms() {
    for syntax in BOTH {
        for (text, kind, fault) in [
            ("<s> <http://e.x/p> _:o .", ParseErrorKind::InvalidIri, "<s>"),
            ("_:s <http://e.x/%zz> _:o .", ParseErrorKind::InvalidIri, "<http://e.x/%zz>"),
            ("_:s <http://e.x/p> <> .", ParseErrorKind::InvalidIri, "<>"),
            ("_:s <http://e.x/p> \"o\"^^<d> .", ParseErrorKind::InvalidIri, "<d>"),
            (
                "_:s <http://e.x/p> \"o\"^^<http://www.w3.org/1999/02/22-rdf-syntax-ns#langString> .",
                ParseErrorKind::ReservedDatatype,
                "<http://www.w3.org/1999/02/22-rdf-syntax-ns#langString>",
            ),
            (
                "_:s <http://e.x/p> \"o\"^^<http://www.w3.org/1999/02/22-rdf-syntax-ns#dirLangString> .",
                ParseErrorKind::ReservedDatatype,
                "<http://www.w3.org/1999/02/22-rdf-syntax-ns#dirLangString>",
            ),
        ] {
            assert_fault(text, syntax, kind, fault);
        }
    }
}

#[test]
fn an_escape_cannot_smuggle_a_character_into_an_iri() {
    for digits in ["0020", "003E", "003C", "0022", "007B", "000A", "0000"] {
        let iri = format!("<http://e.x/{}{digits}>", r"\u");
        assert_fault(&format!("{iri} <http://e.x/p> _:o ."), Syntax::NQuads, ParseErrorKind::InvalidIri, &iri);
    }
    let text = format!("<http://e.x/{}00E9> <http://e.x/p> _:o .", r"\u");
    assert_eq!(lines(&text, Syntax::NQuads).unwrap(), ["<http://e.x/é> <http://e.x/p> _:o ."]);
}

#[test]
fn a_subject_a_predicate_and_a_graph_name_are_read_once_for_as_long_as_they_repeat() {
    for (text, reads) in [
        ("_:s <http://e.x/p> _:o <http://e.x/g> .\n", 4),
        ("_:s <http://e.x/p> _:o <http://e.x/g> .\n_:s <http://e.x/p> _:o <http://e.x/g> .\n", 5),
        (
            "_:s <http://e.x/p> _:o <http://e.x/g> .\n_:s <http://e.x/q> _:o .\n_:t <http://e.x/q> _:o <http://e.x/g> .\n",
            8,
        ),
    ] {
        READS.set(0);
        assert!(lines(text, Syntax::NQuads).is_ok());
        assert_eq!(READS.get(), reads, "{text}");
    }
}

#[test]
fn a_scope_of_another_dictionary_is_refused_at_the_first_blank_node() {
    let (mut other, mut scope) = (Dictionary::new(), BlankScope::new());
    other.blank(&mut scope, "a").unwrap();
    let mut dictionary = Dictionary::new();
    let text = "<http://e.x/s> <http://e.x/p> _:o .";
    let error = statements_in(text, &mut dictionary, &mut scope).find_map(Result::err).unwrap();
    assert_eq!((error.kind(), text.get(error.span())), (ParseErrorKind::UnknownTerm, Some("_:o")));
}

#[test]
fn a_version_line_belongs_to_rdf_1_2() {
    for syntax in BOTH {
        for text in ["VERSION \"1.2\"", "VERSION\t'1.2'\n", "VERSION\"1.2\""] {
            assert_fault(text, syntax, ParseErrorKind::Rdf12Syntax, "VERSION");
        }
        for text in ["VERSIONS", "version \"1.2\"", "VERSION"] {
            assert_fault(text, syntax, ParseErrorKind::UnexpectedToken, text.get(..1).unwrap());
        }
    }
}
