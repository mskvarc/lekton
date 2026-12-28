//! Not part of the API. The check that the fuzz target runs on the private reading in parts, under `--cfg lekton_fuzzing`.

use crate::{Syntax, parts::comparison::Outcome};

/// Checks that a text that is read in at most `count` parts, each on a thread of its own, gives what it gives at once. That
/// holds for the ids, the labels, the terms in the dictionary and the first mistake.
///
/// # Panics
///
/// When the two disagree.
///
/// # Examples
///
/// ```
/// use lekton_nquads::{Syntax, fuzzing};
///
/// let text = "_:a <http://example.com/p> _:b .\n_:b <http://example.com/p> _:a .\n_:c .";
/// fuzzing::check_parts(text, Syntax::NQuads, 3);
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn check_parts(text: &str, syntax: Syntax, count: usize) {
    assert_eq!(
        Outcome::of(text, syntax, Some(count)),
        Outcome::of(text, syntax, None),
        "{text:?} in {count} parts"
    );
}
