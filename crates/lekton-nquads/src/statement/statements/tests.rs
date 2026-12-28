//! Reading one statement after the other.

use crate::{ParseErrorKind, Statement, statements, statements_in};
use lekton_rdf::{BlankScope, Dictionary};
use std::{collections::HashSet, format, vec::Vec};

/// Two statements that share their nodes.
const TWO: &str = "_:a <http://e.x/p> _:b .\n  _:b <http://e.x/p> _:a . # back\n";

#[test]
fn a_statement_is_a_key_of_its_quad_and_its_place() {
    let text = "<http://e.x/s> <http://e.x/p> <http://e.x/o> .\n<http://e.x/s> <http://e.x/p> <http://e.x/o> .\n";
    let mut dictionary = Dictionary::new();
    let mut seen = HashSet::new();
    for _ in 0..2 {
        seen.extend(statements(text, &mut dictionary).map(Result::unwrap));
    }
    assert_eq!(seen.len(), 2);
    assert_eq!(seen.iter().map(Statement::quad).collect::<HashSet<_>>().len(), 1);
}

#[test]
fn a_span_goes_from_the_subject_to_the_dot() {
    let mut dictionary = Dictionary::new();
    let spans: Vec<_> = statements(TWO, &mut dictionary)
        .map(|statement| TWO.get(statement.unwrap().span()).unwrap())
        .collect();
    assert_eq!(spans, ["_:a <http://e.x/p> _:b .", "_:b <http://e.x/p> _:a ."]);
}

#[test]
fn nothing_follows_an_error() {
    let text = format!("{TWO}_:c .\n{TWO}");
    let mut dictionary = Dictionary::new();
    let mut read = statements(&text, &mut dictionary);
    assert_eq!(read.by_ref().flatten().count(), 2);
    assert!(read.next().is_none());

    let mut read = statements("_:c .", &mut dictionary);
    assert!(read.next().is_some_and(|first| first.is_err()));
    assert!(read.next().is_none());
    assert!(read.next().is_none());
}

#[test]
fn terms_from_before_an_error_stay() {
    let mut dictionary = Dictionary::new();
    let text = "_:a <http://e.x/p> \"o\" .\n<http://e.x/s> <http://e.x/q> .";
    let last = statements(text, &mut dictionary).last().unwrap();
    assert_eq!(last.unwrap_err().kind(), ParseErrorKind::UnexpectedToken);
    assert!(dictionary.get_iri("http://e.x/p").is_some());
    assert!(dictionary.get_iri("http://e.x/q").is_some());
}

#[test]
fn each_text_has_labels_of_its_own() {
    let mut dictionary = Dictionary::new();
    let first = statements(TWO, &mut dictionary).next().unwrap().unwrap().quad();
    let second = statements(TWO, &mut dictionary).next().unwrap().unwrap().quad();
    assert_ne!(first.subject(), second.subject());
    assert_eq!(first.predicate(), second.predicate());
}

#[test]
fn a_lent_scope_goes_on_and_keeps_the_labels() -> anyhow::Result<()> {
    let (mut dictionary, mut scope) = (Dictionary::new(), BlankScope::new());
    let first = statements_in(TWO, &mut dictionary, &mut scope).next().unwrap()?.quad();
    assert_eq!(scope.get("a"), Some(first.subject()));

    let mut statements = statements_in("_:c <http://e.x/p> _:a .\n_:d .", &mut dictionary, &mut scope);
    let second = statements.next().unwrap()?.quad();
    assert_eq!(second.object(), first.subject());
    assert_eq!(statements.blank_scope().len(), 3);
    assert_eq!(statements.into_blank_scope().get("c"), Some(second.subject()));
    assert_eq!(scope.get("c"), Some(second.subject()));
    Ok(())
}

#[test]
fn debug_shows_no_text() {
    let mut dictionary = Dictionary::new();
    let statements = statements(TWO, &mut dictionary);
    assert_eq!(format!("{statements:?}"), format!("Statements {{ syntax: NQuads, unread: {}, .. }}", TWO.len()));
}
