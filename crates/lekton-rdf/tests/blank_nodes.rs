//! Blank nodes, their labels and the scopes that hold them (RDF 1.1 Concepts section 3.4).

use lekton_rdf::{BlankScope, Dictionary, TermErrorKind, TermId, TermKind, TermRef, term::BlankRef};
use std::{
    collections::HashSet,
    hash::{BuildHasher, BuildHasherDefault, DefaultHasher},
};

#[test]
fn a_label_names_one_node_in_one_scope() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    let (mut first, mut second) = (BlankScope::new(), BlankScope::new());
    let node = dictionary.blank(&mut first, "b0")?;
    let other = dictionary.blank(&mut second, "b0")?;
    assert_ne!(node, other);
    assert_eq!(dictionary.blank(&mut first, "b0")?, node);
    assert_eq!(dictionary.blank(&mut second, "b0")?, other);
    assert_eq!((first.get("b0"), second.get("b0")), (Some(node), Some(other)));
    assert_eq!((first.label(node), first.label(other)), (Some("b0"), None));
    assert_eq!(dictionary.len(), 2);
    Ok(())
}

#[test]
fn a_fresh_node_has_no_label() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    let mut scope = BlankScope::new();
    let nodes = [
        dictionary.blank(&mut scope, "a")?,
        dictionary.fresh_blank()?,
        dictionary.blank(&mut scope, "b")?,
    ];
    assert_eq!(nodes.map(|node| scope.label(node)), [Some("a"), None, Some("b")]);
    assert_eq!(nodes.map(TermId::kind), [TermKind::Blank; 3]);
    assert_eq!(scope.iter().collect::<Vec<_>>(), [(nodes[0], "a"), (nodes[2], "b")]);
    assert_eq!((&scope).into_iter().count(), scope.len());
    assert_eq!(format!("{scope:?}"), "BlankScope { labels: 2, .. }");
    Ok(())
}

#[test]
fn a_label_outside_the_grammar_is_refused_with_the_place_of_the_defect() {
    let mut dictionary = Dictionary::new();
    let mut scope = BlankScope::new();
    for (label, offset) in [
        ("", 0),
        ("-a", 0),
        (".a", 0),
        ("a.", 1),
        ("a..", 1),
        ("two words", 3),
        ("_:a", 1),
        ("a\u{D7}", 1),
        ("\u{E9}\u{D7}", 2),
    ] {
        let error = dictionary.blank(&mut scope, label).unwrap_err();
        assert_eq!(
            (error.kind(), error.input(), error.offset()),
            (TermErrorKind::InvalidBlankLabel, Some(label), Some(offset))
        );
    }
    assert!(dictionary.is_empty() && scope.is_empty());
    for label in ["a", "0", "_", "a.b", "a-", "a\u{B7}", "\u{E9}", "\u{1F600}"] {
        assert!(dictionary.blank(&mut scope, label).is_ok(), "{label:?}");
    }
}

#[test]
fn a_scope_of_another_dictionary_is_refused_if_it_has_an_unknown_node() -> anyhow::Result<()> {
    let mut scope = BlankScope::new();
    let mut other = Dictionary::new();
    let mut owner = other.clone();
    owner.blank(&mut scope, "a")?;
    let last = owner.blank(&mut scope, "b")?;
    other.fresh_blank()?;
    // A clone gives the same ids, so `other` has one for the node of `a` and none for that of `b`.
    for label in ["a", "b", "c"] {
        let error = other.blank(&mut scope, label).unwrap_err();
        assert_eq!((error.kind(), error.term()), (TermErrorKind::UnknownTerm, Some(last)));
    }
    assert_eq!((other.len(), scope.len()), (1, 2));
    Ok(())
}

#[test]
fn a_scope_counts_the_labels_that_are_left() -> anyhow::Result<()> {
    let (mut dictionary, mut scope) = (Dictionary::new(), BlankScope::new());
    for label in ["a", "b", "c"] {
        dictionary.blank(&mut scope, label)?;
    }
    let mut labels = scope.iter();
    for left in [3, 2, 1, 0] {
        assert_eq!((labels.len(), labels.size_hint()), (left, (left, Some(left))));
        assert_eq!(labels.next().is_some(), left > 0);
    }
    Ok(())
}

#[test]
fn a_blank_node_equals_only_itself() -> anyhow::Result<()> {
    fn view(dictionary: &Dictionary, id: TermId) -> Option<BlankRef<'_>> {
        dictionary.resolve(id).and_then(TermRef::as_blank)
    }
    let mut dictionary = Dictionary::new();
    let (node, other) = (dictionary.fresh_blank()?, dictionary.fresh_blank()?);
    let clone = dictionary.clone();
    assert!(view(&dictionary, node).is_some());
    assert_eq!(view(&dictionary, node), view(&dictionary, node));
    assert_ne!(view(&dictionary, node), view(&dictionary, other));
    assert_ne!(view(&dictionary, node), view(&clone, node));
    let distinct: HashSet<_> = [&dictionary, &clone]
        .into_iter()
        .flat_map(|dictionary| [node, other, node].map(|id| view(dictionary, id)))
        .collect();
    assert_eq!(distinct.len(), 4);
    let hasher = BuildHasherDefault::<DefaultHasher>::default();
    assert!(distinct.iter().map(|view| hasher.hash_one(view)).collect::<HashSet<_>>().len() > 1);
    Ok(())
}
