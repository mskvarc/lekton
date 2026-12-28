//! What `lekton-rdf` writes, read back with the parser of another implementation.

use lekton::rdf::{Document, LanguageTag, Triple, vocab::xsd};
use oxrdf::{GraphName, Literal, NamedNode, NamedOrBlankNode, Quad, Term, vocab::xsd as published};
use oxttl::NQuadsParser;

/// The quads that the other parser reads from the text of a document.
fn read_back(document: &Document) -> anyhow::Result<Vec<Quad>> {
    let text = document.to_string();
    let quads: Result<Vec<Quad>, _> = NQuadsParser::new().for_slice(text.as_bytes()).collect();
    Ok(quads?)
}

#[test]
fn every_character_of_a_literal_is_read_back() -> anyhow::Result<()> {
    let characters: Vec<char> = ('\0'..=char::MAX).collect();
    let mut document = Document::new();
    let node = document.iri("http://example.com/a")?;
    let mut lexicals: Vec<String> = Vec::new();
    for block in characters.chunks(1021) {
        lexicals.push(block.iter().collect());
        lexicals.push(block.iter().flat_map(|&character| [character, '"', character]).collect());
    }
    for lexical in &lexicals {
        let literal = document.literal(lexical, xsd::STRING)?;
        document.insert(Triple::new(node, node, literal)?)?;
    }
    let mut read: Vec<String> = Vec::new();
    for quad in read_back(&document)? {
        let Term::Literal(literal) = quad.object else {
            anyhow::bail!("{} is no literal", quad.object)
        };
        assert_eq!(literal.datatype(), published::STRING);
        read.push(literal.value().to_owned());
    }
    lexicals.sort_unstable();
    read.sort_unstable();
    assert_eq!(read.len(), lexicals.len());
    for (read, lexical) in read.iter().zip(&lexicals) {
        assert_eq!(read, lexical);
    }
    Ok(())
}

#[test]
fn every_kind_of_term_is_read_back() -> anyhow::Result<()> {
    let mut document = Document::new();
    let subject = document.blank("a")?;
    let predicate = document.iri("http://example.com/r\u{E9}sum\u{E9}?q='1'#\u{10000}")?;
    let tagged = document.lang_literal("a\tb", LanguageTag::new("en-GB")?)?;
    let typed = document.literal("01", xsd::INTEGER)?;
    for object in [subject, predicate, tagged, typed] {
        document.insert(Triple::new(subject, predicate, object)?)?;
        document.insert(Triple::new(subject, predicate, object)?.in_graph(predicate)?)?;
        document.insert(Triple::new(subject, predicate, object)?.in_graph(subject)?)?;
    }
    let read = read_back(&document)?;
    assert_eq!(read.len(), 12);
    let iri = NamedNode::new("http://example.com/r\u{E9}sum\u{E9}?q='1'#\u{10000}")?;
    let node = read.first().map(|quad| quad.subject.clone());
    let Some(NamedOrBlankNode::BlankNode(node)) = node else {
        anyhow::bail!("the subject is no blank node")
    };
    let objects = [
        Term::BlankNode(node.clone()),
        Term::NamedNode(iri.clone()),
        Literal::new_language_tagged_literal("a\tb", "en-gb")?.into(),
        Literal::new_typed_literal("01", published::INTEGER).into(),
    ];
    for object in objects {
        for graph in [GraphName::DefaultGraph, iri.clone().into(), node.clone().into()] {
            assert!(read.contains(&Quad::new(node.clone(), iri.clone(), object.clone(), graph)));
        }
    }
    Ok(())
}
