//! Tests of the choice between single changes and one pass over the dataset.

use crate::{Dataset, GraphName, Quad, TermId, TermKind, vocab::rdf};

#[test]
fn one_pass_replaces_single_changes_from_a_32nd_of_the_dataset_on() {
    let quads = (0..64).map(|number| Quad::from_checked(rdf::NIL, rdf::VALUE, TermId::new(TermKind::Literal, number).unwrap(), GraphName::Default));
    let dataset: Dataset = quads.collect();
    assert_eq!((dataset.is_large_part(1), dataset.is_large_part(2)), (false, true));
}
