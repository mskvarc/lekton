//! The auto traits and lifetimes that callers rely on, checked when the test compiles.

use core::{error::Error, hash::Hash};
use lekton_nquads::{Options, ParseError, ParseErrorKind, Statement, Statements, Syntax};

/// Holds for types that move and are shared between threads.
const fn shared<T: Send + Sync + Unpin>() {}

/// Holds for errors that any error type can wrap.
const fn error<T: Error + Send + Sync + Unpin + Clone + 'static>() {}

/// Holds for types that serve as a key.
const fn key<T: Copy + Eq + Hash>() {}

#[test]
fn statements_move_between_threads() {
    shared::<Options>();
    shared::<Statement>();
    shared::<Statements<'_>>();
}

#[test]
fn errors_can_be_wrapped() {
    error::<ParseError>();
    key::<ParseErrorKind>();
}

#[test]
fn a_syntax_is_a_key() {
    key::<Syntax>();
}

#[test]
fn borrows_can_be_shortened() {
    /// Shortens the borrow.
    fn shorten<'short>(long: Statements<'static>) -> Statements<'short> {
        long
    }
    let _ = shorten;
}
