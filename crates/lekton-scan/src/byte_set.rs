//! The byte sets that a kernel searches for.

use core::ops::RangeInclusive;

/// A set of bytes known at compile time, from which every back end derives its constants.
pub(crate) trait ByteSet {
    /// The members, as ranges in ascending order. The bytes of a slice before the first member are what a scan passes.
    const MEMBERS: &'static [RangeInclusive<u8>];
}

/// Whether one of `ranges` holds `byte`.
#[inline]
pub(crate) const fn holds(ranges: &[RangeInclusive<u8>], byte: u8) -> bool {
    let mut ranges = ranges;
    while let [range, rest @ ..] = ranges {
        if *range.start() <= byte && byte <= *range.end() {
            return true;
        }
        ranges = rest;
    }
    false
}
