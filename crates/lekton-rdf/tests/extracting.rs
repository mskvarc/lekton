//! Parts of a document as documents of their own.

use lekton_rdf::{
    Document,
    GraphName,
    Indexes,
    Pattern,
    Quad,
    TermErrorKind,
    TermId,
    Triple,
    iso::isomorphic,
    vocab::{rdf, rdfs, xsd},
};
use std::collections::BTreeSet;

/// How many persons the large document has, fewer under Miri because it is slow.
const PERSONS: u32 = if cfg!(miri) { 20 } else { 300 };

/// A document with a graph for each person, in which a labelled node has an age and a name.
fn persons() -> anyhow::Result<(Document, Vec<TermId>)> {
    let mut document = Document::with_indexes(Indexes::ALL);
    let years = document.iri("http://example.com/years")?;
    let mut nodes = Vec::new();
    for number in 0..PERSONS {
        let graph = document.iri(&format!("http://example.com/graph/{number}"))?;
        let node = document.blank(&format!("person{number}"))?;
        let age = document.literal(&number.to_string(), years)?;
        let name = document.string(&format!("Person {number}"))?;
        document.insert(Triple::new(node, rdf::VALUE, age)?.in_graph(graph)?)?;
        document.insert(Triple::new(node, rdfs::LABEL, name)?.in_graph(graph)?)?;
        nodes.push(node);
    }
    Ok((document, nodes))
}

/// The lines of a document in an order that does not depend on the ids.
fn lines(document: &Document) -> BTreeSet<String> {
    document.to_string().lines().map(String::from).collect()
}

#[test]
fn a_part_has_its_quads_its_labels_and_only_its_terms() -> anyhow::Result<()> {
    let (document, nodes) = persons()?;
    let written = document.to_string();
    for (number, node) in nodes.iter().enumerate().step_by(7) {
        let (part, ids) = document.extract(document.scan(Pattern::ANY.subject(*node)))?;
        let expected: BTreeSet<String> = document
            .scan(Pattern::ANY.subject(*node))
            .map(|quad| quad.display(&document).to_string())
            .collect();
        assert_eq!(lines(&part), expected);
        // The graph, the node, the age with its datatype and the name.
        assert_eq!(part.dictionary().len(), 5);
        assert_eq!(part.dataset().indexes(), Indexes::ALL);
        assert_eq!(part.blank_scope().len(), 1);
        assert_eq!(part.get_blank(&format!("person{number}")), ids.term(*node));
        assert_eq!(nodes.iter().filter(|node| ids.term(**node).is_some()).count(), 1);
        for quad in document.scan(Pattern::ANY.subject(*node)) {
            assert!(ids.quad(quad).is_some_and(|quad| part.contains(quad)));
        }
    }
    assert_eq!(document.to_string(), written);
    Ok(())
}

#[test]
fn the_triples_of_a_graph_go_to_the_default_graph_and_its_quads_do_not() -> anyhow::Result<()> {
    let (document, _) = persons()?;
    let mut quads = 0;
    for graph in document.graphs() {
        let (whole, ids) = document.extract(graph)?;
        let name = graph.name().term().and_then(|name| ids.term(name));
        assert!(whole.iter().all(|quad| quad.graph().term() == name));
        assert_eq!((whole.len(), whole.default_graph().is_empty()), (graph.len(), true));

        let (part, _) = document.extract(graph.iter().map(Quad::triple))?;
        assert!(part.iter().all(|quad| quad.graph() == GraphName::Default));
        assert_eq!(
            part.to_string().lines().collect::<BTreeSet<_>>(),
            graph.display(&document).to_string().lines().collect()
        );
        quads += part.len();
    }
    assert_eq!(quads, document.len());
    Ok(())
}

#[test]
fn all_quads_and_a_compacted_document_say_the_same() -> anyhow::Result<()> {
    let (mut document, _) = persons()?;
    document.iri("http://example.com/unused")?;
    let ((all, _), (compacted, _)) = (document.extract(&document)?, document.compact()?);
    assert_eq!(all.to_string(), compacted.to_string());
    assert_eq!(all.dictionary().len(), document.dictionary().len() - 1);
    assert!(isomorphic(&all, &document)?);
    Ok(())
}

#[test]
fn statements_of_several_queries_are_put_together_once() -> anyhow::Result<()> {
    let (document, nodes) = persons()?;
    let about = |node: TermId| document.scan(Pattern::ANY.subject(node));
    let (part, _) = document.extract(about(nodes[0]).chain(about(nodes[1])).chain(about(nodes[0])))?;
    assert_eq!((part.len(), part.blank_scope().len()), (4, 2));
    let (nothing, _) = document.extract(Vec::<Quad>::new())?;
    assert!(nothing.is_empty() && nothing.dictionary().is_empty());
    Ok(())
}

#[test]
fn a_statement_with_a_foreign_term_is_refused() -> anyhow::Result<()> {
    let (document, nodes) = persons()?;
    let mut elsewhere = document.clone();
    let foreign = elsewhere.iri("http://example.com/foreign")?;
    let statements = [Triple::new(nodes[0], rdf::TYPE, xsd::INTEGER)?, Triple::new(nodes[0], rdf::TYPE, foreign)?];
    let error = document.extract(statements).unwrap_err();
    assert_eq!((error.kind(), error.term()), (TermErrorKind::UnknownTerm, Some(foreign)));
    // A statement that the document does not hold can be taken out if it has the terms.
    assert_eq!(document.extract([statements[0]])?.0.len(), 1);
    Ok(())
}

#[test]
fn a_part_that_is_merged_back_has_nodes_of_its_own() -> anyhow::Result<()> {
    let (mut document, nodes) = persons()?;
    let (part, _) = document.extract(document.scan(Pattern::ANY.subject(nodes[0])))?;
    let before = document.len();
    document.merge(&part)?;
    assert_eq!(document.len(), before + 2);
    Ok(())
}
