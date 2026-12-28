//! The macros that write a statement in the source.

use lekton_rdf::{BlankScope, Dictionary, Document, GraphName, LanguageTag, Quad, TermErrorKind, Triple, quad, triple, vocab::xsd};
use trybuild::TestCases;

#[test]
fn a_triple_has_the_ids_that_the_calls_give() -> anyhow::Result<()> {
    let mut document = Document::new();
    let knows = document.iri("http://e/knows")?;
    let alice = document.iri("http://e/alice")?;
    let bob = document.blank("bob")?;
    let plain = document.literal("Bob", xsd::STRING)?;
    let tagged = document.lang_literal("Bob", LanguageTag::new("en")?)?;
    let regional = document.lang_literal("Bob", LanguageTag::new("de-CH-1996")?)?;
    let typed = document.literal("4", xsd::INTEGER)?;
    let terms = document.dictionary().len();
    let document = &mut document;
    for (written, subject, object) in [
        (triple!(document; <"http://e/alice"> <"http://e/knows"> _:bob)?, alice, bob),
        (triple!(document; _:bob <"http://e/knows"> <"http://e/alice">)?, bob, alice),
        (triple!(document; _:bob <"http://e/knows"> "Bob")?, bob, plain),
        (triple!(document; _:bob <"http://e/knows"> "Bob"@en)?, bob, tagged),
        (triple!(document; _:bob <"http://e/knows"> "Bob"@de-CH-1996)?, bob, regional),
        (
            triple!(document; _:bob <"http://e/knows"> "4"^^<"http://www.w3.org/2001/XMLSchema#integer">)?,
            bob,
            typed,
        ),
    ] {
        assert_eq!(written, Triple::new(subject, knows, object)?);
    }
    assert_eq!(document.dictionary().len(), terms);
    Ok(())
}

#[test]
fn a_quad_takes_a_graph_after_every_form_of_object() -> anyhow::Result<()> {
    let (mut dictionary, mut scope) = (Dictionary::new(), BlankScope::new());
    let people = dictionary.iri("http://e/people")?;
    let node = dictionary.blank(&mut scope, "g")?;
    let (d, s) = (&mut dictionary, &mut scope);
    for (written, graph) in [
        (quad!(d, s; _:a <"http://e/p"> _:b)?, GraphName::Default),
        (quad!(d, s; _:a <"http://e/p"> _:b <"http://e/people">)?, GraphName::Named(people)),
        (quad!(d, s; _:a <"http://e/p"> _:b _:g)?, GraphName::Named(node)),
        (quad!(d, s; <"http://e/a"> <"http://e/p"> <"http://e/b">)?, GraphName::Default),
        (
            quad!(d, s; <"http://e/a"> <"http://e/p"> <"http://e/b"> <"http://e/people">)?,
            GraphName::Named(people),
        ),
        (quad!(d, s; <"http://e/a"> <"http://e/p"> <"http://e/b"> _:g)?, GraphName::Named(node)),
        (quad!(d, s; _:a <"http://e/p"> "b")?, GraphName::Default),
        (quad!(d, s; _:a <"http://e/p"> "b" <"http://e/people">)?, GraphName::Named(people)),
        (quad!(d, s; _:a <"http://e/p"> "b" _:g)?, GraphName::Named(node)),
        (quad!(d, s; _:a <"http://e/p"> "b"@en-GB)?, GraphName::Default),
        (quad!(d, s; _:a <"http://e/p"> "b"@en-GB <"http://e/people">)?, GraphName::Named(people)),
        (quad!(d, s; _:a <"http://e/p"> "b"@en _:g)?, GraphName::Named(node)),
        (quad!(d, s; _:a <"http://e/p"> "b"^^<"http://e/d">)?, GraphName::Default),
        (
            quad!(d, s; _:a <"http://e/p"> "b"^^<"http://e/d"> <"http://e/people">)?,
            GraphName::Named(people),
        ),
        (quad!(d, s; _:a <"http://e/p"> "b"^^<"http://e/d"> _:g)?, GraphName::Named(node)),
    ] {
        assert_eq!(written.graph(), graph);
    }
    Ok(())
}

#[test]
fn a_quad_has_the_ids_that_the_calls_give() -> anyhow::Result<()> {
    let (mut dictionary, mut scope) = (Dictionary::new(), BlankScope::new());
    let (a, p) = (dictionary.blank(&mut scope, "a")?, dictionary.iri("http://e/p")?);
    let (iri, node) = (dictionary.iri("http://e/b")?, dictionary.blank(&mut scope, "b")?);
    let plain = dictionary.literal("b", xsd::STRING)?;
    let tagged = dictionary.lang_literal("b", LanguageTag::new("en-GB")?)?;
    let datatype = dictionary.iri("http://e/d")?;
    let typed = dictionary.literal("b", datatype)?;
    let (d, s) = (&mut dictionary, &mut scope);
    for (written, object, graph) in [
        (quad!(d, s; _:a <"http://e/p"> <"http://e/b">)?, iri, GraphName::Default),
        (quad!(d, s; _:a <"http://e/p"> _:b <"http://e/p">)?, node, GraphName::Named(p)),
        (quad!(d, s; _:a <"http://e/p"> "b" _:a)?, plain, GraphName::Named(a)),
        (quad!(d, s; _:a <"http://e/p"> "b"@en-GB <"http://e/p">)?, tagged, GraphName::Named(p)),
        (quad!(d, s; _:a <"http://e/p"> "b"^^<"http://e/d"> _:a)?, typed, GraphName::Named(a)),
    ] {
        assert_eq!(written, Quad::new(a, p, object, graph)?);
    }
    Ok(())
}

#[test]
fn both_first_arguments_give_the_same_quad() -> anyhow::Result<()> {
    let mut document = Document::new();
    let (mut dictionary, mut scope) = (Dictionary::new(), BlankScope::new());
    let whole: Quad = quad!(&mut document; _:a <"http://e/p"> "\"b\n" <"http://e/g">)?;
    let parts: Quad = quad!(&mut dictionary, &mut scope; _:a <"http://e/p"> "\"b\n" <"http://e/g">)?;
    assert_eq!(whole.display(document.dictionary()).to_string(), parts.display(&dictionary).to_string());
    let line = whole.display_with(document.dictionary(), |_| Some("a")).to_string();
    assert_eq!(line, "_:a <http://e/p> \"\\\"b\\n\" <http://e/g> .");
    Ok(())
}

#[test]
fn a_first_argument_is_evaluated_once() -> anyhow::Result<()> {
    let mut documents = [Document::new(), Document::new(), Document::new()];
    let mut left = documents.iter_mut();
    let _ = triple!(left.next().unwrap(); _:a <"http://e/p"> _:b)?;
    let _ = quad!(left.next().unwrap(); _:a <"http://e/p"> _:b _:g)?;
    assert_eq!(left.count(), 1);

    let mut dictionaries = [Dictionary::new(), Dictionary::new(), Dictionary::new()];
    let mut scopes = [BlankScope::new(), BlankScope::new(), BlankScope::new()];
    let (mut left, mut left_scopes) = (dictionaries.iter_mut(), scopes.iter_mut());
    let _ = triple!(left.next().unwrap(), left_scopes.next().unwrap(); _:a <"http://e/p"> _:b)?;
    let _ = quad!(left.next().unwrap(), left_scopes.next().unwrap(); _:a <"http://e/p"> _:b _:g)?;
    assert_eq!((left.count(), left_scopes.count()), (1, 1));
    Ok(())
}

#[test]
fn constants_of_the_caller_do_not_reach_into_the_macros() {
    TestCases::new().pass("tests/notation/accepted/names_of_the_caller.rs");
}

#[test]
fn what_only_shows_at_run_time_is_an_error_value() {
    let mut document = Document::new();
    let tag = triple!(&mut document; _:a <"http://e/p"> "b"@toolongforatag);
    assert_eq!(tag.err().map(|error| error.kind()), Some(TermErrorKind::InvalidLanguageTag));
    let datatype = triple!(&mut document; _:a <"http://e/p"> "b"^^<"http://www.w3.org/1999/02/22-rdf-syntax-ns#langString">);
    assert_eq!(datatype.err().map(|error| error.kind()), Some(TermErrorKind::ReservedDatatype));
}
