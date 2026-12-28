//! What isomorphism answers for datasets that can be checked by eye.

use lekton_rdf::{
    BlankScope,
    Dataset,
    Dictionary,
    Document,
    GraphName,
    Indexes,
    LanguageTag,
    Quad,
    TermId,
    Triple,
    iso,
    iso::{IsoError, IsoErrorKind, bijection, isomorphic},
    quad,
    triple,
    vocab::{rdf, rdfs, xsd},
};

/// A document with these statements.
fn document<const N: usize>(fill: impl FnOnce(&mut Document) -> anyhow::Result<[Quad; N]>) -> anyhow::Result<Document> {
    let mut document = Document::new();
    let quads = fill(&mut document)?;
    document.insert_all(quads)?;
    Ok(document)
}

#[test]
fn labels_do_not_matter_and_statements_do() -> anyhow::Result<()> {
    let first = document(|d| {
        Ok([
            quad!(&mut *d; _:alice <"http://e/name"> "Alice")?,
            quad!(&mut *d; _:alice <"http://e/knows"> _:bob)?,
        ])
    })?;
    // The terms are added in another order, so no id is the same.
    let second = document(|d| Ok([quad!(&mut *d; _:b0 <"http://e/knows"> _:b1)?, quad!(&mut *d; _:b0 <"http://e/name"> "Alice")?]))?;
    let other = document(|d| Ok([quad!(&mut *d; _:b0 <"http://e/knows"> _:b1)?, quad!(&mut *d; _:b1 <"http://e/name"> "Alice")?]))?;
    assert!(isomorphic(&first, &second)?);
    assert!(isomorphic(&second, &first)?);
    assert!(!isomorphic(&first, &other)?);
    assert!(!isomorphic(&other, &first)?);
    let mapping = bijection(&first, &second)?.unwrap();
    assert_eq!((mapping.len(), mapping.is_empty()), (2, false));
    for (from, to) in [("alice", "b0"), ("bob", "b1")] {
        assert_eq!(first.get_blank(from).and_then(|node| mapping.get(node)), second.get_blank(to));
    }
    Ok(())
}

#[test]
fn statements_without_blank_nodes_are_compared_as_they_are() -> anyhow::Result<()> {
    let first = document(|d| {
        Ok([
            quad!(&mut *d; <"http://e/a"> <"http://e/p"> "x"@en)?,
            quad!(&mut *d; <"http://e/a"> <"http://e/p"> "1")?,
        ])
    })?;
    let same = document(|d| {
        Ok([
            quad!(&mut *d; <"http://e/a"> <"http://e/p"> "1")?,
            quad!(&mut *d; <"http://e/a"> <"http://e/p"> "x"@EN)?,
        ])
    })?;
    assert!(bijection(&first, &same)?.is_some_and(|mapping| mapping.is_empty()));
    // No step is taken for them.
    assert_eq!(iso::Options::new().budget(0).isomorphic(&first, &same), Ok(true));
    for other in [
        document(|d| Ok([quad!(&mut *d; <"http://e/a"> <"http://e/p"> "x"@en)?]))?,
        document(|d| {
            Ok([
                quad!(&mut *d; <"http://e/a"> <"http://e/p"> "x"@en)?,
                quad!(&mut *d; <"http://e/a"> <"http://e/p"> "2")?,
            ])
        })?,
        document(|d| {
            Ok([
                quad!(&mut *d; <"http://e/a"> <"http://e/p"> "x"@de)?,
                quad!(&mut *d; <"http://e/a"> <"http://e/p"> "1")?,
            ])
        })?,
        document(|d| {
            Ok([
                quad!(&mut *d; <"http://e/a"> <"http://e/p"> "x"@en)?,
                quad!(&mut *d; <"http://e/a"> <"http://e/p"> "1"^^<"http://e/d">)?,
            ])
        })?,
        document(|d| {
            Ok([
                quad!(&mut *d; <"http://e/a"> <"http://e/p"> "x"@en)?,
                quad!(&mut *d; <"http://e/a"> <"http://e/p"> "1" <"http://e/g">)?,
            ])
        })?,
        document(|d| {
            Ok([
                quad!(&mut *d; <"http://e/a"> <"http://e/p"> "x"@en)?,
                quad!(&mut *d; <"http://e/a"> <"http://e/p"> _:x)?,
            ])
        })?,
    ] {
        assert!(!isomorphic(&first, &other)?);
        assert!(!isomorphic(&other, &first)?);
    }
    Ok(())
}

#[test]
fn a_blank_node_never_stands_for_an_iri_or_a_literal() -> anyhow::Result<()> {
    let blank = document(|d| Ok([quad!(&mut *d; _:x <"http://e/p"> "1")?]))?;
    let iri = document(|d| Ok([quad!(&mut *d; <"http://e/x"> <"http://e/p"> "1")?]))?;
    assert!(!isomorphic(&blank, &iri)?);
    assert!(!isomorphic(&iri, &blank)?);
    Ok(())
}

#[test]
fn a_node_in_two_positions_differs_from_two_nodes() -> anyhow::Result<()> {
    let once = document(|d| Ok([quad!(&mut *d; _:x <"http://e/p"> _:x)?, quad!(&mut *d; _:y <"http://e/p"> _:z)?]))?;
    let twice = document(|d| Ok([quad!(&mut *d; _:x <"http://e/p"> _:y)?, quad!(&mut *d; _:z <"http://e/p"> _:x)?]))?;
    assert!(!isomorphic(&once, &twice)?);
    let renamed = document(|d| Ok([quad!(&mut *d; _:a <"http://e/p"> _:c)?, quad!(&mut *d; _:b <"http://e/p"> _:b)?]))?;
    assert!(isomorphic(&once, &renamed)?);
    Ok(())
}

#[test]
fn blank_graph_names_are_mapped_too() -> anyhow::Result<()> {
    // The same node names a graph and stands in it, or stands in the graph of the other.
    let own = document(|d| Ok([quad!(&mut *d; _:g <"http://e/p"> "1" _:g)?, quad!(&mut *d; _:h <"http://e/p"> "1" _:h)?]))?;
    let own_too = document(|d| Ok([quad!(&mut *d; _:x <"http://e/p"> "1" _:x)?, quad!(&mut *d; _:g <"http://e/p"> "1" _:g)?]))?;
    let crossed = document(|d| Ok([quad!(&mut *d; _:g <"http://e/p"> "1" _:h)?, quad!(&mut *d; _:h <"http://e/p"> "1" _:g)?]))?;
    let default = document(|d| Ok([quad!(&mut *d; _:g <"http://e/p"> "1")?, quad!(&mut *d; _:h <"http://e/p"> "1")?]))?;
    assert!(isomorphic(&own, &own_too)?);
    assert!(!isomorphic(&own, &crossed)?);
    assert!(!isomorphic(&own, &default)?);
    Ok(())
}

#[test]
fn datasets_that_share_a_dictionary_are_compared_by_view() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    let (mut first_labels, mut second_labels) = (BlankScope::new(), BlankScope::new());
    let first = quad!(&mut dictionary, &mut first_labels; _:x <"http://e/p"> "1")?;
    let second = quad!(&mut dictionary, &mut second_labels; _:x <"http://e/p"> "1")?;
    let mut minimal = Dataset::with_indexes(Indexes::GOSP);
    minimal.extend([second]);
    let first_dataset = Dataset::from_iter([first]);
    let mapping = bijection(first_dataset.view(&dictionary), minimal.view(&dictionary))?;
    assert_eq!(mapping.and_then(|mapping| mapping.get(first.subject())), Some(second.subject()));
    // The two are different datasets for a caller who asks for their quads.
    assert!(!first_dataset.contains(second));
    Ok(())
}

#[test]
fn a_document_is_isomorphic_to_itself_and_to_its_clone() -> anyhow::Result<()> {
    let document = document(|d| Ok([quad!(&mut *d; _:x <"http://e/p"> _:y)?, quad!(&mut *d; _:y <"http://e/p"> _:x)?]))?;
    for other in [&document, &document.clone()] {
        let mapping = bijection(&document, other)?.unwrap();
        assert_eq!(mapping.len(), 2);
        assert!(mapping.iter().all(|(from, to)| from == to));
    }
    Ok(())
}

#[test]
fn a_mapping_is_the_same_every_time_and_names_only_nodes_of_statements() -> anyhow::Result<()> {
    let build = |labels: [&str; 6]| -> anyhow::Result<Document> {
        let mut document = Document::new();
        document.blank("unused")?;
        let next = document.iri("http://e/next")?;
        let nodes = labels.map(|label| document.blank(label));
        for (node, after) in nodes.iter().zip(nodes.iter().cycle().skip(1)) {
            document.insert(Triple::new(node.clone()?, next, after.clone()?)?)?;
        }
        Ok(document)
    };
    let (first, second) = (build(["a", "b", "c", "d", "e", "f"])?, build(["d", "f", "e", "b", "c", "a"])?);
    let pairs = |first: &Document, second: &Document| -> Result<Vec<(TermId, TermId)>, IsoError> { Ok(bijection(first, second)?.iter().flatten().collect()) };
    let once = pairs(&first, &second)?;
    assert_eq!(once.len(), 6);
    let mapping = bijection(&first, &second)?.unwrap();
    let mut left = mapping.iter();
    assert_eq!((left.len(), left.size_hint()), (6, (6, Some(6))));
    left.next();
    assert_eq!((left.len(), left.size_hint()), (5, (5, Some(5))));
    assert_eq!(once, pairs(&first, &second)?);
    let unused = first.get_blank("unused").unwrap();
    assert_eq!(bijection(&first, &second)?.and_then(|mapping| mapping.get(unused)), None);
    Ok(())
}

#[test]
fn an_unknown_term_is_an_error_that_names_its_dataset() -> anyhow::Result<()> {
    let mut other = Dictionary::new();
    let foreign = [other.iri("http://e/a")?, other.fresh_blank()?, other.literal("a", xsd::STRING)?];
    let known = document(|d| Ok([triple!(&mut *d; _:x <"http://e/p"> "1")?.into()]))?;
    let dictionary = Dictionary::new();
    for term in foreign {
        let dataset = Dataset::from_iter([Quad::new(rdf::NIL, rdfs::SEE_ALSO, term, GraphName::Default)?]);
        let view = dataset.view(&dictionary);
        // It is an error even where the sizes of the datasets already differ.
        for (result, name) in [
            (isomorphic(view, &known), "first"),
            (isomorphic(&known, view), "second"),
            (isomorphic(&Document::new(), view), "second"),
            (iso::Options::new().budget(0).isomorphic(view, view), "first"),
        ] {
            let error = result.unwrap_err();
            assert_eq!((error.kind(), error.term(), error.budget()), (IsoErrorKind::UnknownTerm, Some(term), None));
            assert!(error.to_string().contains(name), "{error}");
        }
    }
    Ok(())
}

#[test]
fn a_budget_of_nothing_is_too_little_for_any_blank_node() -> anyhow::Result<()> {
    let one = document(|d| Ok([quad!(&mut *d; _:x <"http://e/p"> "1")?]))?;
    let none = iso::Options::new().budget(0);
    let error = none.isomorphic(&one, &one).unwrap_err();
    assert_eq!((error.kind(), error.term(), error.budget()), (IsoErrorKind::BudgetExceeded, None, Some(0)));
    let error = iso::Options::new().budget(1).isomorphic(&one, &one).unwrap_err();
    assert_eq!(error.budget(), Some(1));
    assert!(error.to_string().contains("budget of 1 "), "{error}");
    assert_eq!(none.isomorphic(&Document::new(), &Document::new()), Ok(true));
    assert_eq!(none.unbounded().isomorphic(&one, &one), Ok(true));
    Ok(())
}

#[test]
fn literals_are_matched_across_dictionaries_by_value_and_not_by_id() -> anyhow::Result<()> {
    let build = |filler: usize| -> anyhow::Result<Document> {
        let mut document = Document::new();
        for number in 0..filler {
            document.iri(&format!("http://e/filler/{number}"))?;
            document.literal(&number.to_string(), xsd::INTEGER)?;
        }
        let metre = document.iri("http://e/metre")?;
        let node = document.fresh_blank()?;
        let values = [
            document.literal("12", metre)?,
            document.literal("13", metre)?,
            document.literal("12", xsd::INTEGER)?,
            document.lang_literal("12", LanguageTag::new("en-GB")?)?,
        ];
        for value in values {
            document.insert(Triple::new(node, rdf::VALUE, value)?)?;
        }
        Ok(document)
    };
    assert!(isomorphic(&build(0)?, &build(5)?)?);
    Ok(())
}
