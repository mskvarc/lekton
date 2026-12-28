//! What a caller learns from an error.

use crate::{Options, ParseError, ParseErrorKind, Syntax};
use core::error::Error;
use std::{format, string::ToString};

/// The error of a text.
fn refuse(text: &str, syntax: Syntax) -> ParseError {
    Options::new().syntax(syntax).parse(text).unwrap_err()
}

#[test]
fn a_message_says_where_what_and_what_is_allowed() {
    for (text, message) in [
        (
            ". ",
            "at line 1, column 1, found '.' where the subject belongs, which is an IRI or a blank node",
        ),
        ("# é\r\n _:é .", "at line 2, column 6, found '.' where the predicate belongs, which is an IRI"),
        (
            "_:a <http://e.x/b>",
            "at line 1, column 19, found the end of the line where the object belongs, which is an IRI, a blank node or a literal",
        ),
        (
            "_:a _:b _:c .",
            "at line 1, column 5, found a blank node where the predicate belongs, which is an IRI",
        ),
        (
            "_:a <http://e.x/b> _:c ; _:d .",
            "at line 1, column 24, found ';' where a graph name or the dot of the statement belongs",
        ),
        (
            "_:a <http://e.x/b> _:c _:d ; .",
            "at line 1, column 28, found ';' where the dot of the statement belongs",
        ),
        (
            "_:a <http://e.x/b> _:c . _:d",
            "at line 1, column 26, found '_' where the line has to end, because it holds one statement",
        ),
        ("_:a <http://e.x/b> _:c", "at line 1, column 23, the line ends without the dot of its statement"),
        ("<a", "at line 1, column 1, the IRI has no closing `>` on its line"),
        ("_:a <http://e.x/b> \"c", "at line 1, column 20, the literal has no closing `\"` on its line"),
        ("<a b>", "at line 1, column 3, an IRI cannot hold ' ' before its closing `>`"),
        ("<a> ", "at line 1, column 1, \"a\" has no scheme, which every IRI begins with"),
        (
            "_:a <http://e/%zz> ",
            "at line 1, column 5, \"http://e/%zz\" is not a valid IRI, what starts at byte 9 of it does not fit",
        ),
        (
            "_:a <http://e.x/b> \"c\"^<",
            "at line 1, column 24, found '<' where the second `^` before a datatype belongs",
        ),
        (
            "_:a <http://e.x/b> \"c\"^^_:d",
            "at line 1, column 25, found '_' where the datatype belongs, which is an IRI",
        ),
        (
            "_:a <http://e.x/b> _:c \"d\"",
            "at line 1, column 24, found a literal where the graph name belongs, which is an IRI or a blank node",
        ),
        (
            concat!("_:a <http://e.x/b> \"", r"\u", "D800"),
            "at line 1, column 21, the escape names no character, which has a number up to 10FFFF outside D800 to DFFF",
        ),
        ("_:a:b ", "at line 1, column 4, the label of a blank node cannot hold a colon"),
        (
            "_:a <http://e.x/b> <<(",
            "at line 1, column 20, a triple term needs RDF 1.2, which is not supported",
        ),
    ] {
        let error = refuse(text, Syntax::NQuads);
        assert_eq!(error.to_string(), message);
        let (line, column) = (error.line(), error.column());
        assert_eq!(format!("at line {line}, column {column}, {}", error.message()), message);
    }
}

#[test]
fn a_message_about_n_triples_asks_for_no_graph_name() {
    for fourth in ["_:d", "<http://e.x/d>", "\"d\"", "\"d\"@en"] {
        assert_eq!(
            refuse(&format!("_:a <http://e.x/b> _:c {fourth} ."), Syntax::NTriples).to_string(),
            "at line 1, column 24, a statement of N-Triples has three terms, and only N-Quads allows a graph name after them"
        );
    }
    for other in ['_', ';'] {
        assert_eq!(
            refuse(&format!("_:a <http://e.x/b> _:c {other} ."), Syntax::NTriples).to_string(),
            format!("at line 1, column 24, found '{other}' where the dot of the statement belongs")
        );
    }
}

#[test]
fn an_error_can_be_kept_and_compared() {
    let error = refuse("<a>", Syntax::NQuads);
    assert_eq!(error.kind(), ParseErrorKind::InvalidIri);
    assert_eq!(error.clone(), error);
    assert_ne!(refuse(" <a>", Syntax::NQuads), error);
    assert!(error.source().is_none());
}
