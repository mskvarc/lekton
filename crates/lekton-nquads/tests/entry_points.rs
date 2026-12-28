//! Every function that reads a text reads it with the same grammar, and all of them give the same.

use lekton_nquads::{Options, ParseError, ParseErrorKind, Statements, Syntax, parse, parse_into, statements, statements_in};
use lekton_rdf::{BlankScope, Dataset, Dictionary, Document};

/// The lines of a dataset in alphabetical order.
fn lines(dataset: &Dataset, dictionary: &Dictionary) -> Vec<String> {
    let mut lines: Vec<String> = dataset.iter().map(|quad| quad.display(dictionary).to_string()).collect();
    lines.sort_unstable();
    lines
}

/// The lines of what a function reads into a new dictionary.
fn read_into(read: impl Fn(&mut Dictionary) -> Result<Dataset, ParseError>) -> Result<Vec<String>, ParseError> {
    let mut dictionary = Dictionary::new();
    let dataset = read(&mut dictionary)?;
    Ok(lines(&dataset, &dictionary))
}

/// What reading a text gives, by the name of what read it.
type Read = Vec<(&'static str, Result<Vec<String>, ParseError>)>;

/// The quads of the statements, or the first mistake.
fn quads(statements: Statements<'_>) -> Result<Dataset, ParseError> {
    statements.map(|statement| statement.map(|statement| statement.quad())).collect()
}

/// The lines of a document in alphabetical order.
fn lines_of(document: &Document) -> Vec<String> {
    lines(document.dataset(), document.dictionary())
}

/// What each method of the options makes of a text.
fn read_with_options(text: &str, options: &Options) -> Read {
    vec![
        ("Options::parse", options.parse(text).map(|document| lines_of(&document))),
        ("Options::parse_into", read_into(|dictionary| options.parse_into(text, dictionary))),
        ("Options::statements", read_into(|dictionary| quads(options.statements(text, dictionary)))),
        (
            "Options::statements_in",
            read_into(|dictionary| quads(options.statements_in(text, dictionary, &mut BlankScope::new()))),
        ),
    ]
}

/// What each function makes of a text of N-Quads.
fn read_with_each(text: &str) -> Read {
    let mut read = read_with_options(text, &Options::new());
    read.extend([
        ("parse", parse(text).map(|document| lines_of(&document))),
        ("parse_into", read_into(|dictionary| parse_into(text, dictionary))),
        ("statements", read_into(|dictionary| quads(statements(text, dictionary)))),
        (
            "statements_in",
            read_into(|dictionary| quads(statements_in(text, dictionary, &mut BlankScope::new()))),
        ),
    ]);
    read
}

/// What each way to read N-Triples makes of a text.
fn read_n_triples(text: &str) -> Read {
    read_with_options(text, &Options::new().syntax(Syntax::NTriples))
}

#[test]
fn every_function_reads_graph_names() {
    let text = concat!(
        "_:a <http://e.x/p> \"o\"@EN <http://e.x/g> .\n",
        "_:b <http://e.x/p> _:a _:g .\n",
        "<http://e.x/s> <http://e.x/p> \"o\" .\n",
    );
    for (name, read) in read_with_each(text) {
        let expected = [
            "<http://e.x/s> <http://e.x/p> \"o\" .",
            "_:b0 <http://e.x/p> \"o\"@en <http://e.x/g> .",
            "_:b1 <http://e.x/p> _:b0 _:b2 .",
        ];
        assert_eq!(read.unwrap(), expected, "{name}");
    }
}

#[test]
fn every_function_reports_a_mistake_in_the_same_way() {
    for (statement, kind, fault, column) in [
        ("_:a <http://e.x/p> _:b \"g\"@en .", ParseErrorKind::InvalidPosition, "\"g\"@en", 24),
        ("_:a <http://e.x/p> _:b _:g _:h .", ParseErrorKind::UnexpectedToken, "_", 28),
        ("\"\u{e9}\" <http://e.x/p> _:b .", ParseErrorKind::InvalidPosition, "\"\u{e9}\"", 1),
        ("_:a <http://e.x/\u{e9}> _:b _:g", ParseErrorKind::MissingDot, "", 27),
    ] {
        let text = format!("# \u{e9}\r\n_:a <http://e.x/p> _:b _:g .\n{statement}\n_:c .");
        for (name, read) in read_with_each(&text) {
            let error = read.unwrap_err();
            assert_eq!((error.kind(), text.get(error.span())), (kind, Some(fault)), "{name}: {statement}");
            assert_eq!((error.line(), error.column()), (3, column), "{name}: {statement}");
        }
    }
}

#[test]
fn a_text_without_graph_names_is_the_same_in_both_syntaxes() {
    let text = "_:a <http://e.x/p> \"o\"@EN .\n_:b <http://e.x/p> _:a .\n<http://e.x/s> <http://e.x/p> \"o\" .\n";
    for (name, read) in read_n_triples(text).into_iter().chain(read_with_each(text)) {
        let expected = [
            "<http://e.x/s> <http://e.x/p> \"o\" .",
            "_:b0 <http://e.x/p> \"o\"@en .",
            "_:b1 <http://e.x/p> _:b0 .",
        ];
        assert_eq!(read.unwrap(), expected, "{name}");
    }
}

#[test]
fn n_triples_refuses_a_fourth_term_and_names_n_quads() {
    for fourth in ["<http://e.x/g>", "_:g", "\"g\"", "\"g\"@en", "\"g\"^^<http://e.x/d>"] {
        let text = format!("# \u{e9}\r\n_:a <http://e.x/\u{e9}> _:b .\n_:a <http://e.x/\u{e9}> _:b {fourth} .\n_:c .");
        for (name, read) in read_n_triples(&text) {
            let error = read.unwrap_err();
            let found = (error.kind(), text.get(error.span()));
            assert_eq!(found, (ParseErrorKind::GraphName, Some(fourth)), "{name}: {fourth}");
            assert_eq!((error.line(), error.column()), (3, 24), "{name}: {fourth}");
            assert!(error.to_string().contains("N-Quads"), "{name}: {error}");
        }
    }
}

#[test]
fn n_triples_asks_for_the_dot_where_no_term_begins() {
    for (name, read) in read_n_triples("_:a <http://e.x/p> _:b _ .") {
        let error = read.unwrap_err();
        assert_eq!((error.kind(), error.span()), (ParseErrorKind::UnexpectedToken, 23..24), "{name}");
        assert_eq!(
            error.to_string(),
            "at line 1, column 24, found '_' where the dot of the statement belongs",
            "{name}"
        );
    }
}
