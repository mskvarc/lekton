//! Writes documents of any terms that the library takes, and reads them back. Every statement has to be there again with the same
//! terms.
#![no_main]

use lekton_nquads::{Options, Syntax};
use lekton_rdf::{Document, GraphName, LanguageTag, Quad, TermId, vocab::xsd};
use libfuzzer_sys::fuzz_target;

/// The step that a byte and two texts name. A step adds a term, or a statement of terms that are there.
type Step<'a> = ([u8; 5], &'a str, &'a str);

fuzz_target!(|steps: Vec<Step<'_>>| {
    let mut document = Document::new();
    let mut terms = vec![xsd::STRING, xsd::INTEGER];
    for step in steps {
        run(&mut document, &mut terms, step);
    }
    let text = document.to_string();
    let read = lekton_nquads::parse(&text);
    assert!(read.is_ok(), "the library does not read what it wrote");
    let Ok(read) = read else { return };
    check(&document, &read);
    // Without a named graph the text is N-Triples too.
    if document.dataset().iter().all(|quad| quad.graph() == GraphName::Default) {
        assert!(
            Options::new()
                .syntax(Syntax::NTriples)
                .parse(&text)
                .is_ok_and(|triples| triples.to_string() == read.to_string())
        );
    }
});

/// Takes one step. A term or a statement that is refused is left out.
fn run(document: &mut Document, terms: &mut Vec<TermId>, ([step, picks @ ..], first, second): Step<'_>) {
    let [subject, predicate, object, graph] = picks.map(|pick| usize::from(pick).checked_rem(terms.len()).and_then(|place| terms.get(place)).copied());
    let term = match step % 8 {
        0 => document.iri(first).ok(),
        1 => document.iri(&format!("http://example.com/{first}")).ok(),
        2 => document.blank(first).ok(),
        3 => document.fresh_blank().ok(),
        4 => subject.and_then(|datatype| document.literal(first, datatype).ok()),
        5 => LanguageTag::new(second).ok().and_then(|tag| document.lang_literal(first, tag).ok()),
        _ => {
            let graph = graph.filter(|_| step >= 0x80).map_or(GraphName::Default, GraphName::Named);
            if let (Some(subject), Some(predicate), Some(object)) = (subject, predicate, object)
                && let Ok(quad) = Quad::new(subject, predicate, object, graph)
            {
                assert!(document.insert(quad).is_ok());
            }
            None
        }
    };
    terms.extend(term);
}

/// Checks that a document that was read has the statements of the one that was written.
fn check(written: &Document, read: &Document) {
    assert_eq!(written.dataset().len(), read.dataset().len());
    for quad in written.dataset() {
        assert!(find_quad(written, quad, read).is_some_and(|quad| read.dataset().contains(quad)));
    }
}

/// A statement of one document in the ids of another, or `None` if that one does not have all of its terms.
fn find_quad(from: &Document, quad: Quad, to: &Document) -> Option<Quad> {
    let term = |term| find(from, term, to);
    let graph = match quad.graph() {
        GraphName::Default => GraphName::Default,
        GraphName::Named(name) => GraphName::Named(term(name)?),
    };
    Quad::new(term(quad.subject())?, term(quad.predicate())?, term(quad.object())?, graph).ok()
}

/// The id in one document of a term of another. A blank node is found by the label it was written with.
fn find(from: &Document, term: TermId, to: &Document) -> Option<TermId> {
    let text = from.resolve(term)?;
    if let Some(iri) = text.as_iri() {
        return to.get_iri(iri.as_str());
    }
    let Some(literal) = text.as_literal() else {
        return to.get_blank(term.display(from).to_string().strip_prefix("_:")?);
    };
    match literal.language() {
        Some(language) => to.get_lang_literal(literal.lexical(), language),
        None => to.get_literal(literal.lexical(), find(from, literal.datatype(), to)?),
    }
}
