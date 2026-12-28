//! Merging dictionaries, joining the parts of one document, and leaving out unused terms.

use lekton_rdf::{
    BlankScope,
    Dataset,
    Dictionary,
    GraphName,
    Indexes,
    LanguageTag,
    Quad,
    TermErrorKind,
    TermId,
    vocab::{rdf, xsd},
};

/// A term of each kind, the literals with an own datatype and with a language.
fn sample(dictionary: &mut Dictionary) -> anyhow::Result<[TermId; 5]> {
    let metre = dictionary.iri("http://example.com/metre")?;
    Ok([
        metre,
        dictionary.literal("12", metre)?,
        dictionary.literal("12", xsd::INTEGER)?,
        dictionary.lang_literal("zw\u{F6}lf", LanguageTag::new("de")?)?,
        dictionary.fresh_blank()?,
    ])
}

#[test]
fn merging_keeps_equal_terms_and_separates_blank_nodes() -> anyhow::Result<()> {
    let (mut dictionary, mut other) = (Dictionary::new(), Dictionary::new());
    dictionary.iri("http://example.com/first")?;
    let here = sample(&mut dictionary)?;
    let there = sample(&mut other)?;
    let count = dictionary.len();
    let ids = dictionary.merge(&other)?;
    assert_eq!(dictionary.len(), count + 1);
    for (here, there) in here.into_iter().zip(there) {
        let moved = ids.term(there);
        assert!(moved.is_some());
        assert_eq!(moved == Some(here), !here.is_blank());
    }
    assert_eq!(ids.term(rdf::TYPE), Some(rdf::TYPE));
    // Merging again gives new blank nodes again.
    assert_ne!(dictionary.merge(&other)?.term(there[4]), ids.term(there[4]));
    Ok(())
}

#[test]
fn a_remap_converts_quads_and_refuses_unknown_terms() -> anyhow::Result<()> {
    let mut other = Dictionary::new();
    let [metre, measure, _, _, node] = sample(&mut other)?;
    let mut dictionary = Dictionary::new();
    dictionary.iri("http://example.com/first")?;
    let ids = dictionary.merge(&other)?;
    let quad = Quad::new(node, metre, measure, GraphName::Named(node))?;
    let moved = ids.quad(quad).unwrap();
    assert_eq!(
        moved.terms().map(Some).collect::<Vec<_>>(),
        quad.terms().map(|term| ids.term(term)).collect::<Vec<_>>()
    );
    let foreign = Dictionary::new().compact([])?.1;
    assert_eq!(foreign.quad(quad), None);
    assert_eq!(
        foreign.quad(Quad::new(rdf::NIL, rdf::TYPE, rdf::LIST, GraphName::Default)?),
        Some(Quad::new(rdf::NIL, rdf::TYPE, rdf::LIST, GraphName::Default)?)
    );
    Ok(())
}

#[test]
fn a_dataset_moves_whole_or_names_the_term_that_did_not() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    let [metre, measure, _, text, node] = sample(&mut dictionary)?;
    let mut dataset = Dataset::with_indexes(Indexes::MINIMAL);
    dataset.extend([
        Quad::new(node, metre, measure, GraphName::Named(node))?,
        Quad::new(node, metre, text, GraphName::Default)?,
    ]);

    let (_, ids) = dictionary.compact(dataset.iter().flat_map(Quad::terms))?;
    let moved = ids.dataset(&dataset)?;
    assert_eq!((moved.len(), moved.indexes()), (2, Indexes::MINIMAL));
    assert!(dataset.iter().all(|quad| ids.quad(quad).is_some_and(|quad| moved.contains(quad))));

    let (_, ids) = dictionary.compact([metre, measure, node])?;
    let error = ids.dataset(&dataset).unwrap_err();
    assert_eq!((error.kind(), error.term()), (TermErrorKind::UnknownTerm, Some(text)));
    Ok(())
}

#[test]
fn parts_of_one_document_are_joined_by_label() -> anyhow::Result<()> {
    let (mut dictionary, mut scope) = (Dictionary::new(), BlankScope::new());
    let early = ["c", "a"].map(|label| dictionary.blank(&mut scope, label));
    let (mut part, mut part_scope) = (Dictionary::new(), BlankScope::new());
    let unlabelled = part.fresh_blank()?;
    let nodes = [("b", None), ("a", Some(1)), ("d", None), ("c", Some(0))];
    let mut moved = Vec::new();
    for (label, known) in nodes {
        moved.push((label, known, part.blank(&mut part_scope, label)?));
        part.fresh_blank()?;
    }
    let ids = dictionary.merge_part(&mut scope, &part, &part_scope)?;
    for (label, known, node) in moved {
        let node = ids.term(node);
        assert_eq!(scope.get(label), node);
        assert_eq!(node.and_then(|node| scope.label(node)), Some(label));
        if let Some(index) = known {
            assert_eq!(node, early[index].as_ref().ok().copied());
        }
    }
    assert_eq!(ids.term(unlabelled).and_then(|node| scope.label(node)), None);
    assert_eq!(scope.len(), 4);
    // Two nodes from before, two new labels and five nodes without one.
    assert_eq!(dictionary.len(), 9);
    // The scope goes on in the joined dictionary, and the labels of the part can follow their nodes too.
    assert_eq!(dictionary.blank(&mut scope, "d").ok(), scope.get("d"));
    let converted = ids.blank_scope(&part_scope)?;
    assert!(
        converted
            .iter()
            .all(|(node, label)| scope.get(label) == Some(node) && converted.label(node) == Some(label))
    );
    assert_eq!(converted.len(), part_scope.len());
    Ok(())
}

#[test]
fn a_part_with_the_wrong_scope_is_refused() -> anyhow::Result<()> {
    let (mut part, mut part_scope) = (Dictionary::new(), BlankScope::new());
    let node = part.blank(&mut part_scope, "a")?;
    let refused = [
        Dictionary::new().merge_part(&mut BlankScope::new(), &Dictionary::new(), &part_scope),
        Dictionary::new().merge_part(&mut part_scope, &Dictionary::new(), &BlankScope::new()),
    ];
    for result in refused {
        let error = result.unwrap_err();
        assert_eq!((error.kind(), error.term()), (TermErrorKind::UnknownTerm, Some(node)));
    }
    Ok(())
}

#[test]
fn compacting_keeps_live_terms_and_the_datatypes_of_live_literals() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    dictionary.iri("http://example.com/unused")?;
    let mut scope = BlankScope::new();
    dictionary.blank(&mut scope, "unused")?;
    let [metre, measure, number, text, node] = sample(&mut dictionary)?;
    let labelled = dictionary.blank(&mut scope, "used")?;
    let foreign = {
        let mut larger = dictionary.clone();
        larger.iri("http://example.com/later")?
    };
    let (smaller, ids) = dictionary.compact([text, measure, measure, node, labelled, rdf::TYPE, foreign])?;
    // The two literals, the datatype of one of them and the two blank nodes.
    assert_eq!(smaller.len(), 5);
    assert_eq!(ids.term(metre), smaller.get_iri("http://example.com/metre"));
    assert_eq!(ids.term(number), None);
    assert_eq!(ids.term(foreign), None);
    for id in [metre, measure, text] {
        assert!(dictionary.resolve(id).is_some());
        assert_eq!(ids.term(id).and_then(|id| smaller.resolve(id)), dictionary.resolve(id));
    }
    let labels = ids.blank_scope(&scope)?;
    assert_eq!(labels.iter().collect::<Vec<_>>(), [(ids.term(labelled).unwrap(), "used")]);
    Ok(())
}

#[test]
fn debug_of_a_remap_counts_the_terms_that_moved() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    let mut terms = sample(&mut dictionary)?.to_vec();
    for number in 0..100 {
        terms.push(dictionary.iri(&format!("http://example.com/{number}"))?);
    }
    // The constant has the same id everywhere, so it does not move.
    for (live, shown) in [(&terms[..], "Remap { terms: 105, .. }"), (&[terms[0], rdf::TYPE], "Remap { terms: 1, .. }")] {
        let (_, ids) = dictionary.compact(live.iter().copied())?;
        assert_eq!(format!("{ids:?}"), shown);
    }
    Ok(())
}
