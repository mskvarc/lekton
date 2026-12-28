//! The auto traits, the copies and the lifetimes that callers rely on, checked when the test compiles.

use core::hash::Hash;
use lekton_rdf::{
    BlankScope,
    Dataset,
    DatasetView,
    Dictionary,
    Document,
    GraphName,
    GraphSlot,
    GraphView,
    Indexes,
    LanguageTag,
    Pattern,
    Position,
    PositionError,
    Quad,
    Remap,
    Slot,
    TermError,
    TermErrorKind,
    TermId,
    TermKind,
    TermRef,
    Triple,
    display::{DisplayGraph, DisplayQuad, DisplayQuadWith, DisplayTerm, DisplayTermWith, Names},
    iso,
    iso::{Bijection, IsoError, IsoErrorKind},
    iter::{BijectionPairs, BlankLabels, Graphs, QuadTerms, Scan, Terms},
    term::{BlankRef, Integer, IriStr, LiteralRef},
};
use std::error::Error;

/// A source of labels as `display_with` takes it.
type Label = fn(TermId) -> Option<&'static str>;

/// Holds for types that move and are shared between threads.
const fn shared<T: Send + Sync + Unpin + Clone>() {}

/// Holds for types that are copied without a thought.
const fn copied<T: Send + Sync + Unpin + Copy>() {}

/// Holds for types that serve as a key.
const fn key<T: Copy + Eq + Hash>() {}

/// Holds for errors that any error type can wrap.
const fn error<T: Error + Send + Sync + Unpin + Clone + 'static>() {}

#[test]
fn owners_move_between_threads() {
    shared::<Document>();
    shared::<Dictionary>();
    shared::<Dataset>();
    shared::<BlankScope>();
    shared::<Remap>();
    shared::<Bijection>();
    shared::<iso::Options>();
}

#[test]
fn iterators_move_between_threads() {
    shared::<Scan<'_>>();
    shared::<Terms<'_>>();
    shared::<Graphs<'_>>();
    shared::<QuadTerms>();
    shared::<BlankLabels<'_>>();
    shared::<BijectionPairs<'_>>();
}

#[test]
fn small_values_and_views_are_copied() {
    copied::<TermId>();
    copied::<TermKind>();
    copied::<Triple>();
    copied::<Quad>();
    copied::<GraphName>();
    copied::<Pattern>();
    copied::<Slot>();
    copied::<GraphSlot>();
    copied::<Indexes>();
    copied::<GraphView<'_>>();
    copied::<DatasetView<'_>>();
    copied::<TermRef<'_>>();
    copied::<IriStr<'_>>();
    copied::<Integer>();
    copied::<BlankRef<'_>>();
    copied::<LiteralRef<'_>>();
    copied::<LanguageTag<'_>>();
    copied::<DisplayTerm<'_>>();
    copied::<DisplayTermWith<'_, Label>>();
    copied::<DisplayQuad<'_>>();
    copied::<DisplayQuadWith<'_, Label>>();
    copied::<DisplayGraph<'_>>();
    copied::<Names<'_>>();
}

#[test]
fn ids_and_statements_are_keys() {
    key::<TermId>();
    key::<TermKind>();
    key::<Triple>();
    key::<Quad>();
    key::<GraphName>();
    key::<Pattern>();
    key::<Slot>();
    key::<GraphSlot>();
    key::<Indexes>();
    key::<Integer>();
    key::<TermRef<'_>>();
    key::<Position>();
    key::<TermErrorKind>();
    key::<IsoErrorKind>();
}

#[test]
fn errors_can_be_wrapped() {
    error::<TermError>();
    error::<PositionError>();
    error::<IsoError>();
}

/// Compiles only if each type is covariant, so that a value with a long borrow serves where a short one is asked for.
macro_rules! assert_covariant {
    ($($type:ident),+ $(,)?) => {
        $({
            /// Shortens the borrow.
            fn shorten<'short>(long: $type<'static>) -> $type<'short> {
                long
            }
            let _ = shorten;
        })+
    };
}

/// A `DisplayTermWith` whose source of labels borrows nothing.
type DisplayTermStatic<'a> = DisplayTermWith<'a, Label>;

/// A `DisplayQuadWith` whose source of labels borrows nothing.
type DisplayQuadStatic<'a> = DisplayQuadWith<'a, Label>;

#[test]
fn borrows_can_be_shortened() {
    assert_covariant!(Scan, Terms, Graphs, BlankLabels, BijectionPairs);
    assert_covariant!(GraphView, DatasetView, TermRef, IriStr, BlankRef, LiteralRef, LanguageTag);
    assert_covariant!(DisplayTerm, DisplayTermStatic, DisplayQuad, DisplayQuadStatic, DisplayGraph, Names);
}

/// Terms borrow from the dictionary and not from the value that was matched, so they can be returned.
fn lexical(dictionary: &Dictionary, id: TermId) -> Option<&str> {
    dictionary.resolve(id).and_then(TermRef::as_literal).map(LiteralRef::lexical)
}

/// The iterators borrow from the dataset and not from the view, so they can be returned.
fn default_graph(dataset: &Dataset) -> Scan<'_> {
    dataset.default_graph().iter()
}

#[test]
fn results_outlive_the_values_they_came_from() {
    let _: for<'a> fn(&'a Dictionary, TermId) -> Option<&'a str> = lexical;
    let _: for<'a> fn(&'a Dataset) -> Scan<'a> = default_graph;
}
