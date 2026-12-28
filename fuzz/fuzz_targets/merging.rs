//! Joins two documents as a merge and as parts of one document, and leaves out unused terms. Each time the statements have to be
//! those of a plain set.
#![no_main]

use lekton_fuzz::{Sample, Statement};
use lekton_rdf::{Dictionary, Document, Quad, Remap, TermId, TermKind, term::LiteralRef};
use libfuzzer_sys::fuzz_target;
use std::collections::BTreeSet;

/// The number of blank nodes that a document can have.
const NODES: u8 = 12;

fuzz_target!(|bytes: &[u8]| {
    let Some(([labelled, split, kept, order], rest)) = bytes.split_first_chunk() else {
        return;
    };
    let labelled = labelled % (NODES + 1);
    let statements: Vec<Statement> = rest.as_chunks().0.iter().take(64).map(|bytes| Statement::read(*bytes, NODES)).collect();
    let (first, second) = statements.split_at(usize::from(*split).min(statements.len()));
    // The nodes of the second document are made in another order, so that ids and labels do not agree by chance.
    let turned = (0..NODES).map(|name| (name + order % NODES) % NODES);
    let (Some(first), Some(second)) = (
        Sample::new(first.iter().copied(), 0..NODES, labelled),
        Sample::new(second.iter().copied(), turned, labelled),
    ) else {
        return;
    };
    check_merge(&first, &second);
    check_parts(&first, &second, labelled);
    check_compact(first, *kept);
});

/// Checks a merge, after which no blank node of the one document is one of the other.
fn check_merge(first: &Sample, second: &Sample) {
    let mut all = first.document.clone();
    let Ok(ids) = all.merge(&second.document) else { return };
    let mut expected = quads(&first.document);
    let old: Vec<TermId> = expected
        .iter()
        .flat_map(|quad| quad.terms())
        .filter(|term| term.kind() == TermKind::Blank)
        .collect();
    let used: BTreeSet<TermId> = second.document.dataset().iter().flat_map(Quad::terms).collect();
    for name in 0..NODES {
        let node = second.node(name);
        let new = node.and_then(|node| ids.term(node));
        // Only the terms of statements are taken over.
        assert_eq!(new.is_some(), node.is_some_and(|node| used.contains(&node)));
        assert!(new.is_none_or(|new| !old.contains(&new)));
        // The labels stay those of the first document.
        assert_eq!(all.get_blank(&format!("n{name}")), first.document.get_blank(&format!("n{name}")));
    }
    expected.extend(moved(second, &ids));
    assert_eq!(quads(&all), expected);
    check_texts(&second.document, &all, &ids);
}

/// Checks a joint reading of parts, after which the nodes of one label are one node and the others stay apart.
fn check_parts(first: &Sample, second: &Sample, labelled: u8) {
    let (mut dictionary, mut dataset, mut scope) = first.document.clone().into_parts();
    let Ok(ids) = dictionary.merge_part(&mut scope, second.document.dictionary(), second.document.blank_scope()) else {
        return;
    };
    let mut expected = quads(&first.document);
    expected.extend(moved(second, &ids));
    dataset.extend(moved(second, &ids));
    let all = Document::from_parts(dictionary, dataset, scope);
    assert!(all.is_ok(), "a part has a term that the dictionary does not have");
    let Ok(all) = all else { return };
    for name in 0..NODES {
        let node = second.node(name).and_then(|node| ids.term(node));
        assert_eq!(node == first.node(name), name < labelled);
    }
    assert_eq!(quads(&all), expected);
    check_texts(&second.document, &all, &ids);
}

/// Checks that a document without its unused terms has the same statements, and that only the used terms are left.
fn check_compact(mut sample: Sample, kept: u8) {
    for (quad, _) in quads(&sample.document)
        .into_iter()
        .zip(0_u32..)
        .filter(|(_, place)| kept.rotate_left(*place) & 1 == 0)
    {
        assert!(sample.document.remove(quad));
    }
    let compacted = sample.document.compact();
    assert!(compacted.is_ok(), "the used terms of a document do not fit into another one");
    let Ok((smaller, ids)) = compacted else { return };
    assert_eq!(quads(&smaller), moved(&sample, &ids));
    check_texts(&sample.document, &smaller, &ids);
    let mut used: BTreeSet<TermId> = sample.document.dataset().iter().flat_map(Quad::terms).collect();
    for name in 0..NODES {
        let node = sample.node(name);
        let new = node.and_then(|node| ids.term(node));
        assert_eq!(new.is_some(), node.is_some_and(|node| used.contains(&node)));
        let label = format!("n{name}");
        assert_eq!(smaller.get_blank(&label), new.filter(|_| sample.document.get_blank(&label).is_some()));
    }
    let literals = used.iter().filter_map(|term| sample.document.resolve(*term)?.as_literal());
    let mut datatypes: BTreeSet<TermId> = literals.map(LiteralRef::datatype).collect();
    used.append(&mut datatypes);
    let built_in = Dictionary::new();
    assert_eq!(
        smaller.dictionary().len(),
        used.iter().filter(|term| built_in.resolve(**term).is_none()).count()
    );
}

/// The statements of a document.
fn quads(document: &Document) -> BTreeSet<Quad> {
    let quads: BTreeSet<Quad> = document.dataset().iter().collect();
    assert_eq!(quads.len(), document.dataset().len());
    quads
}

/// The statements of a document in the ids that its terms have after a move, which joins no two of them.
fn moved(sample: &Sample, ids: &Remap) -> BTreeSet<Quad> {
    let quads: BTreeSet<Quad> = sample.document.dataset().iter().filter_map(|quad| ids.quad(quad)).collect();
    assert_eq!(quads.len(), sample.document.dataset().len());
    quads
}

/// Checks that every IRI and every literal of a statement reads the same after a move.
fn check_texts(from: &Document, to: &Document, ids: &Remap) {
    let terms = from.dataset().iter().flat_map(Quad::terms).filter(|term| term.kind() != TermKind::Blank);
    for term in terms {
        let text = ids.term(term).map(|new| new.display(to.dictionary()).to_string());
        assert_eq!(text, Some(term.display(from.dictionary()).to_string()));
    }
}
