//! What the threads tell one another about mistakes.

use core::sync::atomic::{AtomicUsize, Ordering};

/// The first part of a text that is known to have a mistake.
///
/// A text is refused for its first mistake, so nobody needs what lies in the parts behind it. The parts before it are still
/// read, because one of them can have an earlier mistake.
pub(crate) struct FirstMistake(AtomicUsize);

impl FirstMistake {
    /// No mistake is known.
    pub(crate) const fn new() -> FirstMistake {
        FirstMistake(AtomicUsize::new(usize::MAX))
    }

    /// Records a mistake in the part with this number.
    pub(crate) fn found_in(&self, part: usize) {
        // The number is all that the threads share, so no other write has to be visible with it.
        self.0.fetch_min(part, Ordering::Relaxed);
    }

    /// Whether a part before the one with this number has a mistake.
    pub(crate) fn is_before(&self, part: usize) -> bool {
        self.0.load(Ordering::Relaxed) < part
    }
}
