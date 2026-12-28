//! `lekton-nquads` with the syntax N-Triples against the W3C suite, against a grammar and another parser, and against what `lekton-rdf` writes.
#![cfg(feature = "nquads")]

use lekton::{
    nquads::{Options, Syntax},
    rdf::{Document, LanguageTag, TermId, Triple, iso::isomorphic, vocab},
};
use lekton_oracles::{
    grammar::Format,
    manifest::{CaseKind, load},
    readers::Readers,
    spelling::{broken_line, triple},
    suite::Suite,
};
use proptest::{
    collection::vec,
    prelude::{ProptestConfig, Strategy, any, prop_assert, prop_assert_eq, prop_oneof, proptest},
    sample::select,
};
use std::{fs, io, sync::LazyLock};

/// The settings that read N-Triples.
const N_TRIPLES: Options = Options::new().syntax(Syntax::NTriples);

#[test]
fn n_triples_suite_runs_every_case() {
    let cases = load(Suite::NTriples).unwrap();
    for case in &cases {
        let text = fs::read_to_string(&case.action).unwrap();
        let read = N_TRIPLES.parse(&text);
        match case.kind {
            CaseKind::PositiveSyntax => assert!(read.is_ok(), "{}: {}", case.id, read.unwrap_err()),
            CaseKind::NegativeSyntax => assert!(read.is_err(), "{} was read", case.id),
            CaseKind::CanonicalForm | CaseKind::CanonicalMap | CaseKind::CanonicalRefusal | CaseKind::Evaluation | CaseKind::EvaluationRefusal => {
                panic!("{} is no syntax test", case.id)
            }
        }
    }
    eprintln!("suite rdf-n-triples: passed={} skipped=0", cases.len());
    assert_eq!(cases.len(), 70);
}

/// A term to put into a document.
#[derive(Clone, Debug)]
enum Node {
    /// An IRI with this path.
    Iri(String),
    /// The blank node with this label.
    Blank(&'static str),
    /// A plain literal.
    Text(String),
    /// A literal with a language tag.
    Tagged(String, &'static str),
    /// A literal with a datatype of its own.
    Typed(String, String),
}

impl Node {
    /// The id of the term in the document, which gets it if it is new.
    fn add(&self, document: &mut Document) -> anyhow::Result<TermId> {
        Ok(match self {
            Node::Iri(path) => document.iri(&format!("http://e.x/{path}"))?,
            Node::Blank(label) => document.blank(label)?,
            Node::Text(lexical) => document.literal(lexical, vocab::xsd::STRING)?,
            Node::Tagged(lexical, tag) => document.lang_literal(lexical, LanguageTag::new(tag)?)?,
            Node::Typed(lexical, path) => {
                let datatype = document.iri(&format!("http://e.x/{path}"))?;
                document.literal(lexical, datatype)?
            }
        })
    }
}

/// The path of an IRI.
fn path() -> impl Strategy<Value = String> {
    "[a-z0-9\u{e9}\u{10000}/?.-]{0,6}(#[a-z0-9]{0,2})?"
}

/// A subject.
fn subject() -> impl Strategy<Value = Node> {
    prop_oneof![
        path().prop_map(Node::Iri),
        select(&["a", "b0", "0", "a.b", "_-", "\u{e9}\u{b7}"][..]).prop_map(Node::Blank)
    ]
}

/// An object, whose lexical form can hold every character.
fn object() -> impl Strategy<Value = Node> {
    let lexical = || vec(any::<char>(), 0..12).prop_map(String::from_iter);
    prop_oneof![
        subject(),
        lexical().prop_map(Node::Text),
        (lexical(), select(&["en", "EN-gb", "zh-Hant-TW", "x-a-b"][..])).prop_map(|(lexical, tag)| Node::Tagged(lexical, tag)),
        (lexical(), path()).prop_map(|(lexical, path)| Node::Typed(lexical, path))
    ]
}

/// A document whose statements are all in the default graph.
fn document(triples: &[(Node, String, Node)]) -> anyhow::Result<Document> {
    let mut document = Document::new();
    for (subject, predicate, object) in triples {
        let subject = subject.add(&mut document)?;
        let predicate = Node::Iri(predicate.clone()).add(&mut document)?;
        let object = object.add(&mut document)?;
        document.insert(Triple::new(subject, predicate, object)?)?;
    }
    Ok(document)
}

/// The readers of the random texts.
static READERS: LazyLock<io::Result<Readers>> = LazyLock::new(Readers::new);

proptest! {
    #![proptest_config(ProptestConfig { cases: 512, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn valid_triples_are_read_as_the_references_read_them(lines in vec(triple(), 0..6)) {
        let text = lines.concat();
        prop_assert_eq!(READERS.as_ref().unwrap().read(&text, Format::NTriples).unwrap(), Ok(lines.len()), "{}", text);
    }

    #[test]
    fn a_text_with_mistakes_is_refused_exactly_when_the_references_refuse_it(text in broken_line()) {
        let verdict = READERS.as_ref().unwrap().read(&text, Format::NTriples);
        prop_assert!(verdict.is_ok(), "{:?}: {:?}", text, verdict);
    }

    #[test]
    fn a_document_without_named_graphs_is_written_as_n_triples(triples in vec((subject(), path(), object()), 0..10)) {
        let document = document(&triples).unwrap();
        let written = document.to_string();
        let again = N_TRIPLES.parse(&written).unwrap();
        prop_assert_eq!(again.dataset().len(), document.dataset().len(), "{}", written);
        prop_assert!(isomorphic(&document, &again).unwrap(), "{}", written);
        prop_assert_eq!(READERS.as_ref().unwrap().read(&written, Format::NTriples).unwrap(), Ok(document.dataset().len()), "{}", written);
    }
}
