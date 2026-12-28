//! Terms that follow the same term in the statement before.

use crate::{ParseErrorKind, cursor::Cursor, repetition::LastTerm, statements};
use lekton_rdf::{Dictionary, Quad, vocab::rdf};
use std::vec::Vec;

/// The quads of a text that has no mistake.
fn quads(text: &str, dictionary: &mut Dictionary) -> Vec<Quad> {
    statements(text, dictionary).map(|statement| statement.unwrap().quad()).collect()
}

/// The places at which a text of terms with five characters is read, and not taken from the term before.
fn places_of_reads(text: &str) -> Vec<usize> {
    let mut cursor = Cursor::new(text);
    let (mut last, mut places) = (LastTerm::default(), Vec::new());
    while !cursor.rest().is_empty() {
        let position = cursor.position();
        let id = last.or_read(&mut cursor, |cursor| {
            places.push(position);
            cursor.take(5);
            cursor.skip_blanks();
            Ok(rdf::NIL)
        });
        assert_eq!(id.unwrap(), rdf::NIL);
    }
    places
}

#[test]
fn an_iri_is_read_once_for_as_long_as_it_repeats() {
    assert_eq!(places_of_reads("<a:b><a:b> <a:b>\t<a:c><a:c><a:b>"), [0, 17, 27]);
    // The blanks belong to the text that is compared.
    assert_eq!(places_of_reads("<a:b> <a:b>\t<a:b> <a:b> "), [0, 6, 12]);
}

#[test]
fn a_repeated_term_keeps_its_id_whatever_stands_after_it() {
    let mut dictionary = Dictionary::new();
    let found = quads(
        "<http://e.x/s> <http://e.x/p> <http://e.x/o> <http://e.x/g> .\n\
         <http://e.x/s><http://e.x/p><http://e.x/o><http://e.x/g>.\n\
         <http://e.x/s>  \t<http://e.x/p>\t<http://e.x/o>\t<http://e.x/g>\t.\n\
         <http://e.x/s> <http://e.x/p> <http://e.x/o> <http://e.x/g> .",
        &mut dictionary,
    );
    assert_eq!(found.len(), 4);
    assert!(found.iter().all(|quad| Some(quad) == found.first()));
    assert_eq!(dictionary.len(), 4);
}

#[test]
fn a_term_that_begins_like_the_one_before_is_another_term() {
    let mut dictionary = Dictionary::new();
    let text = "_:a<http://e.x/p>_:a .\n_:ab<http://e.x/p>_:a .\n_:a <http://e.x/p> _:a .\n_:a.b <http://e.x/pp> _:a .\n";
    let found = quads(text, &mut dictionary);
    let [first, second, third, fourth] = found.as_slice() else {
        panic!("four statements");
    };
    assert_eq!(first, third);
    assert_ne!(first.subject(), second.subject());
    assert_ne!(first.subject(), fourth.subject());
    assert_ne!(first.predicate(), fourth.predicate());
}

#[test]
fn a_repeated_term_in_a_position_that_does_not_allow_it_is_a_mistake() {
    let mut dictionary = Dictionary::new();
    let mut statements = statements("_:a <http://e.x/p> _:a .\n_:a _:a _:a .", &mut dictionary);
    assert!(statements.next().is_some_and(|first| first.is_ok()));
    let mistake = statements.next().unwrap().unwrap_err();
    assert_eq!(mistake.kind(), ParseErrorKind::InvalidPosition);
    assert_eq!(mistake.span(), 29..32);
}
