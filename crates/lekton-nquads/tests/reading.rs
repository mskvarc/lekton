//! What a caller of the parser sees.

use core::error::Error;
use lekton_nquads::{Options, ParseErrorKind, Statements, parse, parse_into, statements, statements_in};
use lekton_rdf::{BlankScope, Dataset, Dictionary, Document, GraphName, Indexes, TermRef, vocab};

#[test]
fn a_document_holds_the_terms_as_the_text_means_them() {
    let text = format!(
        "_:a <http://e.x/caf{}00E9> \"tab\\tquote\\\"\"@EN-gb <http://e.x/g> .\n_:a <http://e.x/p> \"42\"^^<{}> .\n",
        r"\u", "http://www.w3.org/2001/XMLSchema#integer"
    );
    let document = parse(&text).unwrap();
    assert_eq!(document.dataset().len(), 2);
    let node = document.blank_scope().get("a").unwrap();
    let cafe = document.get_iri("http://e.x/caf\u{e9}").unwrap();
    let graph = document.get_iri("http://e.x/g").unwrap();
    let number = document.get_literal("42", vocab::xsd::INTEGER).unwrap();
    for quad in document.dataset() {
        assert_eq!(quad.subject(), node);
        if quad.predicate() == cafe {
            assert_eq!(quad.graph(), GraphName::Named(graph));
            let Some(TermRef::Literal(literal)) = document.resolve(quad.object()) else {
                panic!("the object is a literal")
            };
            assert_eq!(literal.lexical(), "tab\tquote\"");
            assert_eq!(literal.language().unwrap().as_str(), "en-gb");
        } else {
            assert_eq!((quad.object(), quad.graph()), (number, GraphName::Default));
        }
    }
}

#[test]
fn a_document_reads_back_what_it_writes() {
    let text = "_:b0 <http://e.x/p> \"\\\"\\\\\\n\\r\\t\\b\\f\u{e9}\" _:b1 .\n_:b1 <http://e.x/p> \"a\"@en .\n";
    let written = parse(text).unwrap().to_string();
    assert_eq!(written, text);
    assert_eq!(parse(&written).unwrap().to_string(), written);
}

#[test]
fn a_document_writes_the_labels_that_it_was_read_with() {
    let text = "_:b1 <http://e.x/p> _:x .\n_:x <http://e.x/p> _:b0 _:b2 .\n";
    let document = parse(text).unwrap();
    let mut lines: Vec<String> = document.to_string().lines().map(String::from).collect();
    lines.sort_unstable();
    assert_eq!(lines, text.lines().collect::<Vec<_>>());
    let again = parse(&document.to_string()).unwrap();
    let labels = |document: &Document| document.blank_scope().iter().map(|(_, label)| String::from(label)).collect::<Vec<_>>();
    let (mut before, mut after) = (labels(&document), labels(&again));
    before.sort_unstable();
    after.sort_unstable();
    assert_eq!(before, after);
}

#[test]
fn options_choose_the_orders() {
    let text = "_:a <http://e.x/p> _:b .";
    let options = Options::new().indexes(Indexes::MINIMAL);
    assert_eq!(options.parse(text).unwrap().dataset().indexes(), Indexes::MINIMAL);
    let mut dictionary = Dictionary::new();
    assert_eq!(options.parse_into(text, &mut dictionary).unwrap().indexes(), Indexes::MINIMAL);
    assert_eq!(parse(text).unwrap().dataset().indexes(), Indexes::default());
    assert_eq!(Options::default().parse(text).unwrap().dataset().indexes(), Indexes::default());
    assert_eq!(parse_into(text, &mut dictionary).unwrap().indexes(), Indexes::default());
}

#[test]
fn what_was_read_so_far_can_be_looked_up_between_two_statements() -> anyhow::Result<()> {
    let text = "_:a <http://e.x/p> _:b .\n_:c <http://e.x/q> _:b .";
    let mut dictionary = Dictionary::new();
    let mut statements = statements(text, &mut dictionary);
    let first = statements.next().unwrap()?;
    assert_eq!(statements.dictionary().get_iri("http://e.x/p"), Some(first.quad().predicate()));
    assert_eq!(statements.dictionary().get_iri("http://e.x/q"), None);
    assert_eq!(statements.blank_scope().get("b"), Some(first.quad().object()));
    let second = statements.next().unwrap()?;
    assert_eq!(text.get(second.span()), Some("_:c <http://e.x/q> _:b ."));
    let labels = statements.into_blank_scope();
    assert_eq!((labels.len(), labels.get("c")), (3, Some(second.quad().subject())));
    Ok(())
}

#[test]
fn each_mistake_has_its_kind_and_place() {
    let lang_string = "http://www.w3.org/1999/02/22-rdf-syntax-ns#langString";
    let dir_lang_string = "http://www.w3.org/1999/02/22-rdf-syntax-ns#dirLangString";
    for (text, kind, fault) in [
        ("_:a _ _:b .", ParseErrorKind::UnexpectedToken, "_"),
        ("_:a <http://e.x/p> _:b <http://e.x/g> _:c .", ParseErrorKind::UnexpectedToken, "_"),
        ("_:a <http://e.x/p", ParseErrorKind::Unterminated, "<http://e.x/p"),
        ("_:a <http://e.x/p> _:b", ParseErrorKind::MissingDot, ""),
        ("_:a <p> _:b .", ParseErrorKind::InvalidIri, "<p>"),
        ("_:a:b <http://e.x/p> _:b .", ParseErrorKind::InvalidBlankLabel, ":"),
        ("_:a <http://e.x/p> \"b\"@1 .", ParseErrorKind::InvalidLanguageTag, "@1"),
        ("_:a <http://e.x/p> \"b\"@ .", ParseErrorKind::InvalidLanguageTag, "@"),
        ("_:a <http://e.x/p> \"\\x\" .", ParseErrorKind::InvalidEscape, "\\x"),
        (
            &format!("_:a <http://e.x/p> \"b\"^^<{lang_string}> ."),
            ParseErrorKind::ReservedDatatype,
            &format!("<{lang_string}>"),
        ),
        (
            &format!("_:a <http://e.x/p> \"b\"^^<{dir_lang_string}> ."),
            ParseErrorKind::ReservedDatatype,
            &format!("<{dir_lang_string}>"),
        ),
        ("\"a\" <http://e.x/p> _:b .", ParseErrorKind::InvalidPosition, "\"a\""),
        ("_:a <http://e.x/p> \"b\"@en--ltr .", ParseErrorKind::Rdf12Syntax, "@en--ltr"),
    ] {
        let error = parse(&format!("\r\n{text}")).unwrap_err();
        assert_eq!(error.kind(), kind, "{text}");
        assert_eq!(text.get(error.span().start - 2..error.span().end - 2), Some(fault), "{text}");
        assert_eq!(error.line(), 2, "{text}");
        assert_eq!(error.column(), error.span().start - 1, "{text}");
        assert!(error.to_string().starts_with(&format!("at line 2, column {}, ", error.column())), "{error}");
        assert!(error.source().is_none());
        assert_eq!(parse(&format!("\r\n{text}")).unwrap_err(), error, "{text}");
        assert_ne!(parse(&format!("\n{text}")).unwrap_err(), error, "{text}");
    }
}

#[test]
fn an_error_shows_its_parts_and_only_the_start_of_a_long_term() {
    let error = parse("\n_:a <b> _:c .").unwrap_err();
    assert_eq!(
        format!("{error:?}"),
        format!(
            "ParseError {{ kind: InvalidIri, span: 5..8, line: 2, column: 5, message: {:?} }}",
            error.message()
        )
    );
    let error = parse(&format!("<{}> _:b _:c .", "a".repeat(100_000))).unwrap_err();
    assert!(format!("{error:?}").len() < 500);
}

#[test]
fn a_label_of_another_dictionary_is_an_unknown_term() {
    let (mut other, mut scope) = (Dictionary::new(), BlankScope::new());
    other.blank(&mut scope, "a").unwrap();
    let mut dictionary = Dictionary::new();
    let refused = statements_in("_:a <http://e.x/p> _:b .", &mut dictionary, &mut scope).find_map(Result::err);
    assert_eq!(refused.map(|error| error.kind()), Some(ParseErrorKind::UnknownTerm));
}

#[test]
fn a_scope_keeps_the_labels_of_a_text_that_breaks_off() -> anyhow::Result<()> {
    let (mut dictionary, mut dataset, mut labels) = (Dictionary::new(), Dataset::new(), BlankScope::new());
    let mut read: Statements<'_> = statements_in("_:a <http://e.x/p> _:b .\n_:a", &mut dictionary, &mut labels);
    let refused = read.find_map(|statement| match statement {
        Ok(statement) => {
            dataset.insert(statement.quad());
            None
        }
        Err(error) => Some(error),
    });
    assert_eq!(refused.map(|error| error.kind()), Some(ParseErrorKind::UnexpectedToken));
    let mut document = Document::from_parts(dictionary, dataset, labels)?;
    let nodes = document.dataset().iter().next().map(|quad| (quad.subject(), quad.object()));
    assert_eq!(nodes, Some((document.blank("a")?, document.blank("b")?)));
    Ok(())
}

#[test]
fn a_text_of_many_megabytes_gives_the_terms_of_its_statements_in_order() {
    use core::fmt::Write;
    let mut text = String::new();
    let mut number = 0;
    while text.len() < 17 << 20 {
        writeln!(
            text,
            "_:n{} <http://e.x/p{}> \"{}\" <http://e.x/g{}> .",
            number % 9_000,
            number % 7,
            "o".repeat(400),
            number % 5_000
        )
        .unwrap();
        number += 1;
    }
    let options = Options::new().indexes(Indexes::MINIMAL);
    let document = options.parse(&text).unwrap();
    let mut dictionary = Dictionary::new();
    let read: Dataset = statements(&text, &mut dictionary).map(|statement| statement.unwrap().quad()).collect();
    assert_eq!(document.dictionary().len(), dictionary.len());
    let on_one_thread = options.clone().max_threads(1).parse(&text).unwrap();
    // The lines have the order of the ids, and without the labels of the text a blank node has its number in the dictionary.
    assert!(on_one_thread.to_string().lines().eq(document.to_string().lines()));
    let numbered = |dataset: &Dataset, dictionary: &Dictionary| dataset.view(dictionary).to_string();
    let expected = numbered(document.dataset(), document.dictionary());
    assert!(numbered(&read, &dictionary).lines().eq(expected.lines()));

    text.push_str("_:n0 <http://e.x/p> .");
    let error = options.parse(&text).unwrap_err();
    assert_eq!(options.max_threads(1).parse(&text).unwrap_err(), error);
    assert_eq!((error.kind(), error.line(), error.column()), (ParseErrorKind::UnexpectedToken, number + 1, 21));
}
