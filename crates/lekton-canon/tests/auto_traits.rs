//! The auto traits and lifetimes that callers rely on, checked when the test compiles.

use core::{error::Error, hash::Hash};
use lekton_canon::{CanonError, CanonErrorKind, Canonical, DatasetHash, HashAlgorithm, Labels, Options};

/// Holds for types that move and are shared between threads.
const fn shared<T: Send + Sync + Unpin + Clone>() {}

/// Holds for errors that any error type can wrap.
const fn error<T: Error + Send + Sync + Unpin + Clone + 'static>() {}

/// Holds for types that serve as a key.
const fn key<T: Clone + Eq + Hash>() {}

/// Holds for values that are copied and sorted.
const fn sortable<T: Copy + Ord>() {}

#[test]
fn values_move_between_threads() {
    shared::<Canonical>();
    shared::<DatasetHash>();
    shared::<HashAlgorithm>();
    shared::<Labels<'_>>();
    shared::<Options>();
}

#[test]
fn errors_can_be_wrapped() {
    error::<CanonError>();
}

#[test]
fn hashes_and_kinds_are_keys() {
    key::<DatasetHash>();
    key::<HashAlgorithm>();
    key::<CanonErrorKind>();
}

#[test]
fn a_hash_is_copied_and_sorted() {
    sortable::<DatasetHash>();
}

#[test]
fn borrows_can_be_shortened() {
    /// Shortens the borrow.
    fn shorten<'short>(long: Labels<'static>) -> Labels<'short> {
        long
    }
    let _ = shorten;
}
