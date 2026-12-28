//! Terms of two dictionaries compare as RDF 1.1 Concepts sections 3.2 and 3.3 say.

use lekton_rdf::{Dictionary, LanguageTag, TermKind, TermRef, vocab::xsd};
use std::{
    collections::HashSet,
    hash::{BuildHasher, BuildHasherDefault, DefaultHasher},
};

/// A dictionary with the same terms as every other, whose ids depend on `padding`.
fn dictionary(padding: usize) -> anyhow::Result<(Dictionary, Vec<lekton_rdf::TermId>)> {
    let mut dictionary = Dictionary::new();
    for number in 0..padding {
        dictionary.iri(&format!("http://example.com/{number}"))?;
        dictionary.literal(&number.to_string(), xsd::INTEGER)?;
    }
    let metre = dictionary.iri("http://example.com/metre")?;
    let foot = dictionary.iri("http://example.com/foot")?;
    let ids = vec![
        metre,
        foot,
        dictionary.literal("1", metre)?,
        dictionary.literal("1", foot)?,
        dictionary.literal("1", xsd::STRING)?,
        dictionary.lang_literal("1", LanguageTag::new("en")?)?,
        dictionary.lang_literal("1", LanguageTag::new("de")?)?,
        dictionary.literal("2", metre)?,
    ];
    Ok((dictionary, ids))
}

#[test]
fn equal_terms_are_equal_under_different_ids() -> anyhow::Result<()> {
    let hasher = BuildHasherDefault::<DefaultHasher>::default();
    let ((left, left_ids), (right, right_ids)) = (dictionary(0)?, dictionary(5)?);
    assert_ne!(left_ids, right_ids);
    for (row, left_id) in left_ids.iter().enumerate() {
        for (column, right_id) in right_ids.iter().enumerate() {
            let (left, right) = (left.resolve(*left_id).unwrap(), right.resolve(*right_id).unwrap());
            assert_eq!(left == right, row == column, "{left:?} and {right:?}");
            assert_eq!(hasher.hash_one(left) == hasher.hash_one(right), row == column);
        }
    }
    let distinct: HashSet<TermRef<'_>> = left_ids
        .iter()
        .filter_map(|id| left.resolve(*id))
        .chain(right_ids.iter().filter_map(|id| right.resolve(*id)))
        .collect();
    assert_eq!(distinct.len(), left_ids.len());
    Ok(())
}

#[test]
fn a_term_is_read_as_the_kind_that_it_has() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    let (blank, literal) = (dictionary.fresh_blank()?, dictionary.literal("1", xsd::INTEGER)?);
    for (term, kind) in [(xsd::STRING, TermKind::Iri), (blank, TermKind::Blank), (literal, TermKind::Literal)] {
        let view = dictionary.resolve(term).unwrap();
        assert_eq!(view.kind(), kind);
        let is_read = [view.as_iri().is_some(), view.as_blank().is_some(), view.as_literal().is_some()];
        assert_eq!(is_read, [TermKind::Iri, TermKind::Blank, TermKind::Literal].map(|other| other == kind));
    }
    Ok(())
}
