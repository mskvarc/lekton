//! The text of terms, statements, graphs and documents, held to the canonical form of N-Quads in appendix A of RDF
//! Dataset Canonicalization.

use lekton_rdf::{
    BlankScope,
    Dataset,
    Dictionary,
    Document,
    GraphName,
    LanguageTag,
    Pattern,
    Quad,
    TermId,
    TermRef,
    Triple,
    display::Names,
    iso::bijection,
    vocab::{rdf, rdfs, xsd},
};
use std::{collections::BTreeSet, fmt::Write};

/// The text of one term.
fn text(dictionary: &Dictionary, term: TermId) -> String {
    term.display(dictionary).to_string()
}

/// How a character is written in a string, read off appendix A case by case.
fn canonical(character: char) -> String {
    let short = match u32::from(character) {
        0x08 => 'b',
        0x09 => 't',
        0x0A => 'n',
        0x0C => 'f',
        0x0D => 'r',
        0x22 => '"',
        0x5C => '\\',
        code @ (0x00..=0x07 | 0x0B | 0x0E..=0x1F | 0x7F | 0xFFFE | 0xFFFF) => return format!("\\u{code:04X}"),
        _ => return character.into(),
    };
    ['\\', short].iter().collect()
}

#[test]
fn every_character_is_escaped_as_the_canonical_form_asks() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    let characters: Vec<char> = ('\0'..=char::MAX).collect();
    assert_eq!(characters.len(), 0x11_0000 - 0x800);
    for block in characters.chunks(1009) {
        let lexical: String = block.iter().collect();
        let expected: String = block.iter().copied().map(canonical).collect();
        let literal = dictionary.literal(&lexical, xsd::STRING)?;
        assert_eq!(text(&dictionary, literal), format!("\"{expected}\""));
    }
    Ok(())
}

#[test]
fn an_escape_is_found_wherever_it_stands() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    // U+E000 and U+FF01 begin with the bytes 0xEE and 0xEF, the second of which U+FFFF begins with too.
    for special in ['"', '\\', '\n', '\u{1}', '\u{7F}', '\u{FFFF}', '\u{FF01}', '\u{E000}'] {
        for before in 0..70 {
            let plain = "\u{E9}a".repeat(before);
            for after in ["", "a", "\""] {
                let literal = dictionary.literal(&format!("{plain}{special}{after}"), xsd::STRING)?;
                let after: String = after.chars().map(canonical).collect();
                assert_eq!(text(&dictionary, literal), format!("\"{plain}{}{after}\"", canonical(special)));
            }
        }
    }
    Ok(())
}

#[test]
fn escapes_that_stand_close_together_are_all_written() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    let specials = ["\n", "\\\"", "\u{1}", "\u{7F}", "\u{FFFF}", "\u{FF21}", "\u{E9}\t"];
    for gap in 0..12 {
        let plain = "~".repeat(gap);
        // The texts pass every small number of written bytes in front of a special character.
        for before in 240..270 {
            for special in specials {
                let lexical = format!("{}{special}{plain}\r{plain}{special}\"", format!("{plain}\"").repeat(before / (gap + 2)));
                for start in 0..=gap.min(3) {
                    let lexical = format!("\"{}{lexical}", " ".repeat(start));
                    let expected: String = lexical.chars().map(canonical).collect();
                    let literal = dictionary.literal(&lexical, xsd::STRING)?;
                    assert_eq!(text(&dictionary, literal), format!("\"{expected}\""));
                }
            }
        }
    }
    Ok(())
}

#[test]
fn a_literal_shows_its_language_or_a_datatype_other_than_string() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    let metre = dictionary.iri("http://example.com/metre")?;
    for (literal, expected) in [
        (dictionary.literal("", xsd::STRING)?, "\"\""),
        (dictionary.literal("a b", xsd::STRING)?, "\"a b\""),
        (dictionary.literal("01", xsd::INTEGER)?, "\"01\"^^<http://www.w3.org/2001/XMLSchema#integer>"),
        (dictionary.literal("\"", metre)?, "\"\\\"\"^^<http://example.com/metre>"),
        (dictionary.lang_literal("a", LanguageTag::new("en-GB")?)?, "\"a\"@en-gb"),
        (dictionary.lang_literal("\t", LanguageTag::new("de")?)?, "\"\\t\"@de"),
    ] {
        assert_eq!(text(&dictionary, literal), expected);
    }
    Ok(())
}

#[test]
fn an_iri_is_written_as_it_was_added() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    for iri in ["http://example.com/%7Ea?b#c", "http://example.com/r\u{E9}sum\u{E9}\u{10000}", "urn:a:b'c"] {
        let id = dictionary.iri(iri)?;
        assert_eq!(text(&dictionary, id), format!("<{iri}>"));
    }
    Ok(())
}

#[test]
fn a_statement_has_one_space_after_each_term_and_a_dot() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    let subject = dictionary.iri("http://example.com/s")?;
    let predicate = dictionary.iri("http://example.com/p")?;
    let object = dictionary.literal("o", xsd::STRING)?;
    let graph = dictionary.iri("http://example.com/g")?;
    let node = dictionary.fresh_blank()?;
    let triple = Triple::new(subject, predicate, object)?;
    let line = "<http://example.com/s> <http://example.com/p> \"o\"";
    assert_eq!(triple.display(&dictionary).to_string(), format!("{line} ."));
    assert_eq!(Quad::from(triple).display(&dictionary).to_string(), format!("{line} ."));
    let named = triple.in_graph(graph)?;
    assert_eq!(named.display(&dictionary).to_string(), format!("{line} <http://example.com/g> ."));
    let node_text = text(&dictionary, node);
    assert_eq!(triple.in_graph(node)?.display(&dictionary).to_string(), format!("{line} {node_text} ."));
    Ok(())
}

#[test]
fn blank_nodes_of_one_dictionary_never_share_a_label() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    let (mut first, mut second) = (BlankScope::new(), BlankScope::new());
    let mut nodes = vec![dictionary.blank(&mut first, "b1")?, dictionary.blank(&mut second, "b1")?];
    for _ in 0..20 {
        nodes.push(dictionary.fresh_blank()?);
    }
    let mut labels: Vec<String> = nodes.iter().map(|node| text(&dictionary, *node)).collect();
    let mut scope = BlankScope::new();
    for label in &labels {
        dictionary.blank(&mut scope, label.strip_prefix("_:").unwrap())?;
    }
    labels.sort_unstable();
    labels.dedup();
    assert_eq!(labels.len(), nodes.len());
    Ok(())
}

#[test]
fn a_caller_labels_blank_nodes_in_every_position() -> anyhow::Result<()> {
    let mut document = Document::new();
    let (alice, graph) = (document.blank("alice")?, document.blank("graph")?);
    let fresh = document.fresh_blank()?;
    let quad = Triple::new(alice, rdfs::LABEL, fresh)?.in_graph(graph)?;
    let (dictionary, labels) = (document.dictionary(), document.blank_scope());
    let line = quad.display_with(dictionary, |blank| Some(labels.label(blank).unwrap_or("none")));
    assert_eq!(line.to_string(), "_:alice <http://www.w3.org/2000/01/rdf-schema#label> _:none _:graph .");
    Ok(())
}

#[test]
fn a_node_that_the_caller_gives_no_label_is_written_as_without_the_caller() -> anyhow::Result<()> {
    let mut document = Document::new();
    let (alice, bob) = (document.blank("alice")?, document.blank("bob")?);
    let (fresh, clash) = (document.fresh_blank()?, document.blank("b2")?);
    document.insert(Triple::new(alice, rdfs::SEE_ALSO, bob)?)?;
    let someone = |blank: TermId| (blank == alice).then_some("someone");
    for names in [
        Names::from(&document),
        document.view().into(),
        (document.dictionary(), document.blank_scope()).into(),
    ] {
        assert_eq!(alice.display_with(names, someone).to_string(), "_:someone");
        for node in [bob, fresh, clash] {
            assert_eq!(node.display_with(names, someone).to_string(), node.display(names).to_string());
        }
        for quad in &document {
            let line = "_:someone <http://www.w3.org/2000/01/rdf-schema#seeAlso> _:bob .";
            assert_eq!(quad.display_with(names, someone).to_string(), line);
            assert_eq!(quad.triple().display_with(names, someone).to_string(), line);
        }
    }
    // A dictionary has no labels to keep.
    assert_eq!(bob.display_with(document.dictionary(), someone).to_string(), "_:b1");
    // A label of the caller is told apart from the one that a node without a label gets.
    assert_eq!(alice.display_with(&document, |blank| (blank == alice).then_some("b2")).to_string(), "_:b2_");
    Ok(())
}

#[test]
fn a_term_and_a_triple_get_the_labels_that_a_quad_gets() -> anyhow::Result<()> {
    let mut document = Document::new();
    let (first, second) = (document.blank("b1")?, document.blank("b0")?);
    let fresh = document.fresh_blank()?;
    let clash = document.blank("b2")?;
    let labels = document.blank_scope();
    let dictionary = document.dictionary();
    for (term, expected) in [
        (first, "_:b1"),
        (second, "_:b0"),
        (fresh, "_:b2"),
        (clash, "_:b2_"),
        (rdf::NIL, "<http://www.w3.org/1999/02/22-rdf-syntax-ns#nil>"),
    ] {
        assert_eq!(term.display_with(dictionary, |blank| labels.label(blank)).to_string(), expected);
        assert_eq!(term.display((dictionary, labels)).to_string(), expected);
    }
    let triple = Triple::new(first, rdfs::SEE_ALSO, clash)?;
    let line = triple.display_with(dictionary, |blank| labels.label(blank)).to_string();
    assert_eq!(line, "_:b1 <http://www.w3.org/2000/01/rdf-schema#seeAlso> _:b2_ .");
    assert_eq!(line, Quad::from(triple).display_with(dictionary, |blank| labels.label(blank)).to_string());
    Ok(())
}

#[test]
fn a_document_writes_the_labels_of_its_file_in_every_form() -> anyhow::Result<()> {
    let mut document = Document::new();
    // The labels are those that the dictionary would give to the other node.
    let (first, second) = (document.blank("b1")?, document.blank("b0")?);
    document.add(first, rdf::REST, second)?;
    let quad = Triple::new(first, rdf::REST, second)?;
    let line = format!("_:b1 {} _:b0 .", text(document.dictionary(), rdf::REST));

    assert_eq!([first, second].map(|node| node.display(&document).to_string()), ["_:b1", "_:b0"]);
    assert_eq!(quad.display(&document).to_string(), line);
    assert_eq!(Quad::from(quad).display(&document).to_string(), line);
    assert_eq!(document.default_graph().display(&document).to_string(), format!("{line}\n"));
    assert_eq!(document.to_string(), format!("{line}\n"));
    assert_eq!(document.view().to_string(), format!("{line}\n"));

    // A view and the parts of the document give the same labels as the document.
    let (view, parts) = (document.view(), (document.dictionary(), document.blank_scope()));
    assert_eq!([first.display(view).to_string(), first.display(parts).to_string()], ["_:b1", "_:b1"]);
    assert_eq!([quad.display(view).to_string(), quad.display(parts).to_string()], [line.as_str(); 2]);
    assert_eq!(document.default_graph().display(view).to_string(), format!("{line}\n"));
    assert_eq!(document.default_graph().display(parts).to_string(), format!("{line}\n"));

    // Without the document, the labels are those of the dictionary.
    let plain = format!("_:b0 {} _:b1 .\n", text(document.dictionary(), rdf::REST));
    let without_labels = document.dataset().view(document.dictionary());
    assert_eq!(without_labels.to_string(), plain);
    assert_eq!(document.default_graph().display(document.dictionary()).to_string(), plain);
    assert_eq!(document.default_graph().display(without_labels).to_string(), plain);
    Ok(())
}

#[test]
fn a_dataset_is_written_with_the_labels_of_what_its_view_is_given() -> anyhow::Result<()> {
    let mut document = Document::new();
    let (first, second) = (document.blank("one")?, document.blank("two")?);
    document.add(first, rdf::REST, second)?;
    document.add(second, rdf::REST, rdf::NIL)?;
    let found: Dataset = document.scan(Pattern::ANY.subject(second)).collect();

    let [rest, nil] = [rdf::REST, rdf::NIL].map(|term| text(document.dictionary(), term));
    let (labelled, plain) = (format!("_:two {rest} {nil} .\n"), format!("_:b1 {rest} {nil} .\n"));
    assert_eq!(found.view(&document).to_string(), labelled);
    assert_eq!(found.view(document.view()).to_string(), labelled);
    assert_eq!(found.view((document.dictionary(), document.blank_scope())).to_string(), labelled);
    assert_eq!(found.view(document.dictionary()).to_string(), plain);
    assert_eq!(found.view((document.dictionary(), &BlankScope::new())).to_string(), plain);
    Ok(())
}

#[test]
fn a_document_tells_nodes_without_a_label_from_those_of_its_file() -> anyhow::Result<()> {
    let mut document = Document::new();
    let labelled = ["b2", "b2_", "b3", "x"].map(|label| document.blank(label));
    let mut nodes = labelled.into_iter().collect::<Result<Vec<_>, _>>()?;
    // The dictionary has the labels `b4` and `b5` for these, and `b2` and `b3` for nodes that the file named.
    nodes.extend([document.fresh_blank()?, document.fresh_blank()?]);
    let labels: Vec<String> = nodes.iter().map(|node| node.display(&document).to_string()).collect();
    assert_eq!(labels, ["_:b2", "_:b2_", "_:b3", "_:x", "_:b4", "_:b5"]);

    // Now the file has a label that a node without one gets.
    let late = document.blank("b4")?;
    assert_eq!(late.display(&document).to_string(), "_:b4_");
    assert_eq!(nodes[4].display(&document).to_string(), "_:b4");

    document.add(late, rdf::REST, nodes[4])?;
    let moved = document.merge(&document.clone())?;
    let after = [late, nodes[4], moved.term(late).unwrap(), moved.term(nodes[4]).unwrap()];
    let texts: BTreeSet<String> = after.iter().map(|node| node.display(&document).to_string()).collect();
    assert_eq!(texts.len(), 4);
    Ok(())
}

#[test]
fn a_label_that_reads_like_the_one_of_a_node_without_a_label_is_changed() -> anyhow::Result<()> {
    let mut document = Document::new();
    let mut expected: Vec<(TermId, String)> = Vec::new();
    for number in 0..4 {
        expected.push((document.fresh_blank()?, format!("_:b{number}")));
    }
    // The nodes 0 to 3 have no label, and the ones from 4 on have these.
    for (label, written) in [
        ("b1", "b1_"),
        ("b1_", "b1__"),
        ("b1__", "b1___"),
        ("b3__", "b3___"),
        ("b0", "b0_"),
        ("b4", "b4"),
        ("b5_", "b5_"),
        ("b99", "b99"),
        ("b01", "b01"),
        ("b00", "b00"),
        ("b1_a", "b1_a"),
        ("b", "b"),
        ("b_", "b_"),
        ("1", "1"),
        ("b4294967296", "b4294967296"),
        ("b536870912", "b536870912"),
        ("alice", "alice"),
    ] {
        expected.push((document.blank(label)?, format!("_:{written}")));
    }
    let labels = document.blank_scope();
    for (node, text) in &expected {
        let quad = Quad::new(*node, rdf::TYPE, rdf::LIST, GraphName::Default)?;
        let line = quad.display_with(document.dictionary(), |blank| labels.label(blank)).to_string();
        assert_eq!(line.split(' ').next(), Some(text.as_str()));
    }
    let texts: BTreeSet<&str> = expected.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(texts.len(), expected.len());
    Ok(())
}

#[test]
fn the_labels_of_a_file_keep_the_nodes_of_merged_documents_apart() -> anyhow::Result<()> {
    let (mut all, mut other) = (Document::new(), Document::new());
    for (document, text) in [(&mut all, "one"), (&mut other, "two")] {
        let node = document.blank("b1")?;
        let text = document.literal(text, xsd::STRING)?;
        document.insert(Triple::new(node, rdfs::LABEL, text)?)?;
    }
    all.merge(&other)?;
    let labels = all.blank_scope();
    let lines: Vec<String> = all
        .dataset()
        .iter()
        .map(|quad| quad.display_with(all.dictionary(), |blank| labels.label(blank)).to_string())
        .collect();
    let subjects: BTreeSet<&str> = lines.iter().filter_map(|line| line.split(' ').next()).collect();
    assert_eq!(subjects, BTreeSet::from(["_:b1", "_:b1_"]));
    Ok(())
}

#[test]
fn a_document_has_a_line_for_each_quad_and_a_graph_one_for_each_triple() -> anyhow::Result<()> {
    let mut document = Document::new();
    assert_eq!(document.to_string(), "");
    let graph = document.iri("http://example.com/g")?;
    let triple = Triple::new(rdf::NIL, rdf::TYPE, rdf::LIST)?;
    document.insert(triple)?;
    document.insert(triple.in_graph(graph)?)?;

    let mut by_quad = String::new();
    for quad in document.dataset() {
        writeln!(by_quad, "{}", quad.display(document.dictionary()))?;
    }
    assert_eq!(by_quad.lines().count(), 2);
    assert_eq!(document.to_string(), by_quad);
    assert_eq!(document.view().to_string(), by_quad);

    let line = format!("{}\n", triple.display(document.dictionary()));
    for view in document.dataset().graphs() {
        assert_eq!(view.display(document.dictionary()).to_string(), line);
    }
    Ok(())
}

#[test]
fn a_term_that_the_dictionary_lacks_is_no_valid_term_in_the_text() -> anyhow::Result<()> {
    let mut other = Dictionary::new();
    let iri = other.iri("http://example.com/a")?;
    let terms = [iri, other.fresh_blank()?, other.literal("a", iri)?];
    let dictionary = Dictionary::new();
    for term in terms {
        assert_eq!(text(&dictionary, term), "<unknown term>");
    }
    let quad = Quad::new(terms[1], rdf::TYPE, terms[2], GraphName::Named(terms[0]))?;
    let expected = "<unknown term> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <unknown term> <unknown term> .";
    assert_eq!(quad.display(&dictionary).to_string(), expected);
    // Labels are asked for the nodes of the dictionary only.
    assert_eq!(quad.display_with(&dictionary, |_| Some("node")).to_string(), expected);
    let dataset = Dataset::from_iter([quad]);
    assert_eq!(dataset.view(&dictionary).to_string(), format!("{expected}\n"));
    Ok(())
}

#[test]
fn equal_calls_give_equal_text() -> anyhow::Result<()> {
    let build = || -> anyhow::Result<String> {
        let mut document = Document::new();
        for number in 0..200 {
            let subject = document.blank(&format!("n{}", number % 7))?;
            let predicate = document.iri(&format!("http://example.com/{}", number % 5))?;
            let object = document.literal(&number.to_string(), xsd::INTEGER)?;
            document.insert(Triple::new(subject, predicate, object)?)?;
        }
        Ok(document.to_string())
    };
    // Every dictionary has hash seeds of its own.
    assert_eq!(build()?, build()?);
    Ok(())
}

#[test]
fn debug_of_what_borrows_a_document_leaves_the_terms_out() -> anyhow::Result<()> {
    let mut document = Document::new();
    let secret = document.iri("http://example.com/secret")?;
    let node = document.blank("node")?;
    document.insert(Triple::new(secret, rdf::VALUE, node)?)?;
    let dictionary = document.dictionary();
    let quad = document.dataset().iter().next().unwrap();
    let shown = [
        format!("{document:?}"),
        format!("{:?}", document.view()),
        format!("{:?}", secret.display(dictionary)),
        format!("{:?}", secret.display_with(dictionary, |_| None::<&str>)),
        format!("{:?}", quad.display(dictionary)),
        format!("{:?}", quad.display_with(dictionary, |_| None::<&str>)),
        format!("{:?}", document.dataset().default_graph().display(dictionary)),
    ];
    assert!(shown.iter().all(|text| !text.contains("secret")));
    assert!(shown[0].contains("BlankScope { labels: 1, .. }") && !shown[0].contains("node"));
    assert_eq!(shown[1], "DatasetView { quads: 1, .. }");
    assert!(shown[2..].iter().all(|text| text.starts_with("Display")));

    let dataset = document.dataset();
    assert_eq!(format!("{:?}", dataset.iter()), "Scan { .. }");
    assert_eq!(format!("{:?}", Names::from(&document)), "Names { terms: 2, .. }");
    assert_eq!(format!("{:?}", dataset.subjects(Pattern::ANY)), "Terms { .. }");
    assert_eq!(format!("{:?}", dataset.graphs()), "Graphs { .. }");
    assert_eq!(format!("{:?}", document.blank_scope().iter()), "BlankLabels { left: 1, .. }");
    let mapping = bijection(&document, &document)?.unwrap();
    assert_eq!(format!("{:?}", mapping.iter()), "BijectionPairs { left: 1, .. }");
    assert_eq!(format!("{mapping:?}"), "Bijection { pairs: 1, .. }");
    let blank = document.resolve(node).and_then(TermRef::as_blank);
    assert_eq!(format!("{blank:?}"), format!("Some(BlankRef {{ id: {node:?}, .. }})"));
    Ok(())
}
