//! Documents, which keep their quads, their terms and their labels together.

use lekton_rdf::{
    BlankScope,
    Dataset,
    Dictionary,
    Document,
    GraphName,
    GraphView,
    Indexes,
    LanguageTag,
    Pattern,
    Position,
    Quad,
    TermError,
    TermErrorKind,
    TermId,
    Triple,
    iso::isomorphic,
    vocab::{rdf, rdfs, xsd},
};

/// A document that has two quads about a labelled and an unlabelled node, and an IRI that no quad uses.
fn sample() -> anyhow::Result<(Document, [Quad; 2])> {
    let mut document = Document::with_indexes(Indexes::MINIMAL);
    document.iri("http://example.com/unused")?;
    let node = document.blank("node")?;
    let fresh = document.fresh_blank()?;
    let graph = document.iri("http://example.com/graph")?;
    let text = document.lang_literal("Zw\u{F6}lf", LanguageTag::new("de")?)?;
    let quads = [
        Triple::new(node, rdfs::LABEL, text)?.in_graph(graph)?,
        Triple::new(node, rdf::REST, fresh)?.into(),
    ];
    assert_eq!(document.insert_all(quads)?, 2);
    Ok((document, quads))
}

/// The term that an error of the kind `UnknownTerm` names.
fn unknown<T>(result: Result<T, TermError>) -> Option<TermId> {
    let error = result.err()?;
    assert_eq!(error.kind(), TermErrorKind::UnknownTerm);
    error.term()
}

/// The text of a term.
fn text(document: &Document, term: Option<TermId>) -> Option<String> {
    term.map(|term| term.display(document.dictionary()).to_string())
}

#[test]
fn terms_are_found_after_they_were_added_and_not_before() -> anyhow::Result<()> {
    let mut document = Document::new();
    let german = LanguageTag::new("de")?;
    assert_eq!(document.get_iri("http://example.com/a"), None);
    assert_eq!(document.get_blank("a"), None);
    assert_eq!(document.get_literal("a", xsd::STRING), None);
    assert_eq!(document.get_lang_literal("a", german), None);
    assert!(document.dictionary().is_empty());
    let iri = document.iri("http://example.com/a")?;
    let blank = document.blank("a")?;
    let literal = document.literal("a", xsd::STRING)?;
    let tagged = document.lang_literal("a", german)?;
    assert_eq!(document.get_iri("http://example.com/a"), Some(iri));
    assert_eq!(document.get_blank("a"), Some(blank));
    assert_eq!(document.get_literal("a", xsd::STRING), Some(literal));
    assert_eq!(document.get_lang_literal("a", german), Some(tagged));
    assert!([iri, blank, literal, tagged].into_iter().all(|term| document.resolve(term).is_some()));
    assert_eq!(document.blank_scope().label(blank), Some("a"));
    Ok(())
}

#[test]
fn a_statement_with_a_foreign_term_is_refused_in_every_position() -> anyhow::Result<()> {
    let mut other = Dictionary::new();
    let iri = other.iri("http://example.com/a")?;
    let (blank, literal) = (other.fresh_blank()?, other.literal("a", xsd::STRING)?);
    let mut document = Document::new();
    for (quad, term) in [
        (Quad::new(blank, rdf::TYPE, rdf::LIST, GraphName::Default)?, blank),
        (Quad::new(rdf::NIL, iri, rdf::LIST, GraphName::Default)?, iri),
        (Quad::new(rdf::NIL, rdf::VALUE, literal, GraphName::Default)?, literal),
        (Quad::new(rdf::NIL, rdf::TYPE, rdf::LIST, GraphName::Named(iri))?, iri),
    ] {
        assert_eq!(unknown(document.insert(quad)), Some(term));
        let known = Quad::new(rdf::NIL, rdf::TYPE, rdf::LIST, GraphName::Default)?;
        assert_eq!(unknown(document.insert_all([known, quad])), Some(term));
        let parts = Document::from_parts(Dictionary::new(), Dataset::from_iter([known, quad]), BlankScope::new());
        assert_eq!(unknown(parts), Some(term));
        assert!(document.dataset().is_empty());
    }
    Ok(())
}

#[test]
fn a_label_of_a_foreign_node_is_refused() -> anyhow::Result<()> {
    let (mut dictionary, mut scope) = (Dictionary::new(), BlankScope::new());
    let node = dictionary.blank(&mut scope, "a")?;
    assert_eq!(unknown(Document::from_parts(Dictionary::new(), Dataset::new(), scope.clone())), Some(node));
    let document = Document::from_parts(dictionary, Dataset::new(), scope)?;
    assert_eq!(document.get_blank("a"), Some(node));
    Ok(())
}

#[test]
fn parts_come_back_as_they_went_in() -> anyhow::Result<()> {
    let (document, quads) = sample()?;
    let written = document.to_string();
    let (dictionary, dataset, labels) = document.into_parts();
    let document = Document::from_parts(dictionary, dataset, labels)?;
    assert_eq!(document.to_string(), written);
    assert_eq!(document.dataset().indexes(), Indexes::MINIMAL);
    assert_eq!(document.get_blank("node"), Some(quads[0].subject()));
    Ok(())
}

#[test]
fn a_document_without_its_labels_keeps_its_nodes_and_quads() -> anyhow::Result<()> {
    let (mut document, quads) = sample()?;
    let node = quads[0].subject();
    let labels = document.take_blank_scope();
    assert_eq!((labels.get("node"), labels.len()), (Some(node), 1));
    assert_eq!((document.get_blank("node"), document.blank_scope().len()), (None, 0));
    assert!(quads.into_iter().all(|quad| document.contains(quad)));
    assert_ne!(document.blank("node")?, node);
    Ok(())
}

#[test]
fn a_document_without_its_dataset_keeps_its_terms_and_indexes_only() -> anyhow::Result<()> {
    let (mut document, quads) = sample()?;
    let terms = document.dictionary().len();
    let dataset = document.take_dataset();
    assert_eq!((dataset.len(), dataset.indexes()), (2, Indexes::MINIMAL));
    assert!(quads.into_iter().all(|quad| dataset.contains(quad)));
    assert_eq!((document.len(), document.dictionary().len()), (0, terms));
    assert_eq!((document.dataset().indexes(), document.blank_scope().len()), (Indexes::MINIMAL, 0));
    assert_eq!(document.insert_all(quads)?, 2);
    Ok(())
}

#[test]
fn adding_counts_only_what_is_new() -> anyhow::Result<()> {
    let (mut document, [first, second]) = sample()?;
    assert!(!document.insert(first)?);
    assert_eq!(document.insert_all([first, second, first])?, 0);
    assert!(document.remove(first));
    assert!(!document.remove(first));
    assert_eq!(document.insert_all([first, second, first])?, 1);
    assert_eq!(document.insert_all(Vec::<Triple>::new())?, 0);
    assert_eq!(document.remove_matching(Pattern::ANY), 2);
    Ok(())
}

#[test]
fn merging_keeps_blank_nodes_apart_and_joins_equal_terms() -> anyhow::Result<()> {
    let (mut document, quads) = sample()?;
    let (other, other_quads) = sample()?;
    let terms = document.dictionary().len();
    let ids = document.merge(&other)?;
    assert_eq!(document.dataset().len(), 4);
    assert_eq!(document.dictionary().len(), terms + 2);
    let node = quads[0].subject();
    let moved = ids.term(other_quads[0].subject());
    assert!(moved.is_some_and(|moved| moved != node));
    // The label stays with the node that had it here.
    assert_eq!(document.get_blank("node"), Some(node));
    assert_eq!(moved.and_then(|moved| document.blank_scope().label(moved)), None);
    for quad in other_quads {
        assert!(ids.quad(quad).is_some_and(|quad| document.dataset().contains(quad)));
    }
    Ok(())
}

#[test]
fn merging_a_part_of_a_document_takes_over_the_terms_of_that_part_only() -> anyhow::Result<()> {
    let mut source = Document::new();
    let metre = source.iri("http://example.com/metre")?;
    let (list, other) = (source.blank("list")?, source.blank("other")?);
    let length = source.literal("12", metre)?;
    let label = source.literal("a label that nobody asks for", xsd::STRING)?;
    source.insert(Triple::new(list, rdf::VALUE, length)?)?;
    source.insert(Triple::new(other, rdfs::LABEL, label)?)?;
    let about: Dataset = source.dataset().scan(Pattern::ANY.subject(list)).collect();

    let mut target = Document::new();
    let taken = target.blank("list")?;
    let ids = target.merge(about.view(source.dictionary()))?;
    assert_eq!(target.dataset().len(), 1);
    // The node of the target, the new node, the literal and its datatype.
    assert_eq!(target.dictionary().len(), 4);
    assert_eq!((ids.term(other), ids.term(label)), (None, None));
    assert_eq!(ids.term(metre), target.get_iri("http://example.com/metre"));
    assert_eq!(ids.term(rdf::VALUE), Some(rdf::VALUE));
    assert!(ids.term(list).is_some_and(|node| node != taken && target.blank_scope().label(node).is_none()));
    assert_eq!(text(&target, ids.term(length)), text(&source, Some(length)));
    assert!(isomorphic(&target, about.view(source.dictionary()))?);
    Ok(())
}

#[test]
fn merging_a_dataset_with_an_unknown_term_adds_nothing() -> anyhow::Result<()> {
    let (mut document, _) = sample()?;
    let (other, _) = sample()?;
    let mut elsewhere = other.clone();
    let foreign = elsewhere.iri("http://example.com/foreign")?;
    let mut dataset = other.dataset().clone();
    dataset.insert(Quad::new(foreign, rdf::TYPE, rdf::LIST, GraphName::Default)?);
    let (terms, written) = (document.dictionary().len(), document.to_string());
    assert_eq!(unknown(document.merge(dataset.view(other.dictionary())).map(drop)), Some(foreign));
    assert_eq!((document.dictionary().len(), document.to_string()), (terms, written));
    Ok(())
}

#[test]
fn datasets_that_one_document_fills_share_its_terms_and_no_blank_nodes() -> anyhow::Result<()> {
    let mut document = Document::new();
    let mut nodes = Vec::new();
    for _ in 0..2 {
        let node = document.blank("node")?;
        let text = document.literal("text", xsd::STRING)?;
        document.insert(Triple::new(node, rdf::VALUE, text)?)?;
        let dataset = document.take_dataset();
        assert_eq!(dataset.objects(Pattern::ANY.subject(node)).collect::<Vec<_>>(), [text]);
        nodes.push(node);
    }
    // One text and two nodes.
    assert_eq!(document.dictionary().len(), 3);
    assert_ne!(nodes[0], nodes[1]);
    Ok(())
}

#[test]
fn compacting_returns_a_smaller_document_and_leaves_this_one() -> anyhow::Result<()> {
    let (mut document, [first, second]) = sample()?;
    document.blank("unused")?;
    document.remove(second);
    let (terms, written) = (document.dictionary().len(), document.to_string());
    let (compacted, ids) = document.compact()?;
    assert_eq!((document.dictionary().len(), document.to_string()), (terms, written));
    // A graph name, a blank node and a text. The predicate is built in.
    assert_eq!(compacted.dictionary().len(), 3);
    assert_eq!(compacted.dataset().indexes(), Indexes::MINIMAL);
    assert_eq!(compacted.dataset().iter().map(Some).collect::<Vec<_>>(), [ids.quad(first)]);
    assert_eq!(ids.term(second.object()), None);
    assert_eq!(compacted.get_blank("node"), ids.term(first.subject()));
    assert_eq!(compacted.get_blank("unused"), None);
    assert_eq!(compacted.blank_scope().len(), 1);
    assert_eq!(text(&compacted, ids.term(first.object())), text(&document, Some(first.object())));
    Ok(())
}

#[test]
fn compacting_keeps_the_datatype_of_a_literal() -> anyhow::Result<()> {
    let mut document = Document::new();
    let metre = document.iri("http://example.com/metre")?;
    let length = document.literal("12", metre)?;
    document.insert(Triple::new(rdf::NIL, rdf::VALUE, length)?)?;
    let (compacted, _) = document.compact()?;
    assert_eq!(compacted.dictionary().len(), 2);
    assert_eq!(compacted.to_string(), document.to_string());
    Ok(())
}

#[test]
fn giving_back_free_room_changes_nothing_else() -> anyhow::Result<()> {
    for indexes in [Indexes::MINIMAL, Indexes::default(), Indexes::ALL] {
        let mut document = Document::with_indexes(indexes);
        let mut nodes = Vec::new();
        for number in 0..500 {
            let node = document.blank(&format!("b{number}"))?;
            let value = document.literal(&number.to_string(), xsd::INTEGER)?;
            document.insert(Triple::new(node, rdf::VALUE, value)?)?;
            nodes.push(node);
        }
        for node in nodes.iter().step_by(3) {
            document.remove_matching(Pattern::ANY.subject(*node));
        }
        let before = document.clone();
        document.shrink_to_fit();
        assert_eq!(document.to_string(), before.to_string());
        assert_eq!(document.dataset().indexes(), indexes);
        for node in &nodes {
            let pattern = Pattern::ANY.subject(*node);
            assert!(document.dataset().scan(pattern).eq(before.dataset().scan(pattern)));
            assert_eq!(document.blank_scope().label(*node), before.blank_scope().label(*node));
        }

        let more = document.iri("http://example.com/more")?;
        assert!(document.insert(Triple::new(more, rdf::TYPE, rdf::LIST)?)?);
        assert_eq!(document.dataset().len(), before.dataset().len() + 1);
    }
    Ok(())
}

#[test]
fn a_statement_of_three_terms_goes_to_the_default_graph() -> anyhow::Result<()> {
    let mut document = Document::new();
    let alice = document.iri("http://example.com/alice")?;
    let name = document.string("Alice")?;
    assert!(document.add(alice, rdfs::LABEL, name)?);
    assert!(!document.add(alice, rdfs::LABEL, name)?);
    assert_eq!(document.iter().collect::<Vec<_>>(), [Quad::new(alice, rdfs::LABEL, name, GraphName::Default)?]);

    for (subject, predicate, position) in [(name, rdfs::LABEL, Position::Subject), (alice, name, Position::Predicate)] {
        let error = document.add(subject, predicate, alice).unwrap_err();
        assert_eq!(error.kind(), TermErrorKind::InvalidPosition);
        assert_eq!(error.position_error().map(|error| error.position()), Some(position));
    }
    assert_eq!(document.len(), 1);
    assert_eq!(unknown(Document::new().add(alice, rdfs::LABEL, name)), Some(alice));
    Ok(())
}

#[test]
fn a_statement_of_four_terms_goes_to_its_graph() -> anyhow::Result<()> {
    let mut document = Document::new();
    let alice = document.iri("http://example.com/alice")?;
    let people = document.iri("http://example.com/people")?;
    let node = document.fresh_blank()?;
    let name = document.string("Alice")?;
    for graph in [GraphName::Named(people), GraphName::Named(node), GraphName::Default] {
        assert!(document.add_to_graph(alice, rdfs::LABEL, name, graph)?);
        assert!(!document.add_to_graph(alice, rdfs::LABEL, name, graph)?);
        assert!(document.contains(Quad::new(alice, rdfs::LABEL, name, graph)?));
    }
    // A term names its graph, and the default graph is the one that `add` adds to.
    assert!(!document.add_to_graph(alice, rdfs::LABEL, name, people)?);
    assert!(!document.add(alice, rdfs::LABEL, name)?);

    for (subject, predicate, graph, position) in [
        (name, rdfs::LABEL, people, Position::Subject),
        (alice, node, people, Position::Predicate),
        (alice, rdfs::LABEL, name, Position::Graph),
    ] {
        let error = document.add_to_graph(subject, predicate, alice, graph).unwrap_err();
        assert_eq!(error.kind(), TermErrorKind::InvalidPosition);
        assert_eq!(error.position_error().map(|error| error.position()), Some(position));
    }
    assert_eq!(document.len(), 3);
    assert_eq!(unknown(Document::new().add_to_graph(rdf::NIL, rdf::TYPE, rdf::LIST, people)), Some(people));
    Ok(())
}

#[test]
fn a_triple_means_the_statement_of_the_default_graph() -> anyhow::Result<()> {
    let (mut document, [named, unnamed]) = sample()?;
    let (from_named, from_default) = (named.triple(), unnamed.triple());
    assert!(document.graph(named.graph()).contains(from_named));
    assert!(!document.contains(from_named) && !document.dataset().contains(from_named));
    assert!(document.contains(from_default) && document.dataset().contains(from_default));

    assert!(Pattern::ANY.default_graph().matches(from_named));
    assert!(!Pattern::ANY.graph(named.graph()).matches(from_named));

    let (_, ids) = document.compact()?;
    assert_eq!(ids.quad(from_named), ids.quad(Quad::from(from_named)));
    assert_ne!(ids.quad(from_named), ids.quad(named));

    let mut dataset = document.dataset().clone();
    assert!(!dataset.remove(from_named) && dataset.remove(from_default));
    assert!(!document.remove(from_named) && document.remove(from_default));
    assert_eq!(document.iter().collect::<Vec<_>>(), [named]);
    assert!(document.insert(from_named)?);
    assert_eq!(document.len(), 2);
    Ok(())
}

#[test]
fn a_plain_text_is_a_literal_of_the_datatype_string() -> anyhow::Result<()> {
    let mut document = Document::new();
    assert_eq!(document.get_string("Alice"), None);
    let name = document.string("Alice")?;
    assert_eq!(document.literal("Alice", xsd::STRING)?, name);
    assert_eq!(document.get_string("Alice"), Some(name));
    assert_eq!(document.get_literal("Alice", xsd::STRING), Some(name));
    assert_ne!(document.lang_literal("Alice", LanguageTag::new("en")?)?, name);
    assert_eq!(document.get_string("Bob"), None);
    Ok(())
}

#[test]
fn a_document_answers_as_its_dataset_does() -> anyhow::Result<()> {
    assert!(Document::new().is_empty());
    let (document, quads) = sample()?;
    let dataset = document.dataset();
    assert_eq!((document.len(), document.is_empty()), (2, false));
    assert!(document.iter().eq(dataset));
    assert!((&document).into_iter().eq(dataset));
    assert!(quads.into_iter().all(|quad| document.contains(quad)));
    let absent = Quad::from(quads[0].triple());
    assert!(!document.contains(absent));

    let [labelled, _] = quads;
    for pattern in [Pattern::ANY, Pattern::ANY.predicate(rdfs::LABEL), Pattern::ANY.object(rdf::NIL)] {
        assert!(document.scan(pattern).eq(dataset.scan(pattern)));
        assert!(document.subjects(pattern).eq(dataset.subjects(pattern)));
        assert!(document.predicates(pattern).eq(dataset.predicates(pattern)));
        assert!(document.objects(pattern).eq(dataset.objects(pattern)));
    }
    let names: Vec<_> = document.graphs().map(GraphView::name).collect();
    assert_eq!(names, [GraphName::Default, labelled.graph()]);
    assert_eq!(document.graph(labelled.graph()).iter().collect::<Vec<_>>(), [labelled]);
    assert_eq!(document.default_graph().iter().collect::<Vec<_>>(), [quads[1]]);
    Ok(())
}

#[test]
fn what_is_read_from_a_graph_stays_in_that_graph() -> anyhow::Result<()> {
    let (mut document, [named, unnamed]) = sample()?;
    let graph = document.graph(named.graph());
    let read: Vec<Quad> = graph.iter().chain(graph.scan(Pattern::ANY.predicate(named.predicate()))).collect();
    assert_eq!(read, [named, named]);

    let mut copy = Dataset::new();
    copy.extend(document.graph(named.graph()));
    assert!(copy.contains(named) && copy.default_graph().is_empty());
    assert_eq!(document.extract(document.graph(named.graph()))?.0.default_graph().len(), 0);

    let moved = named.triple().in_graph(document.default_graph().name())?;
    assert_eq!(moved, Quad::from(named.triple()));
    assert!(!document.insert(named)?);
    assert!(document.remove(named));
    assert_eq!(document.iter().collect::<Vec<_>>(), [unnamed]);
    Ok(())
}
