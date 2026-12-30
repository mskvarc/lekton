//! The comparison of every back end with the scalar reference, for the tests and the fuzz targets.

use crate::{
    byte_set::ByteSet,
    kernel::{Find, back_ends, scalar},
    label::LabelStop,
    stop::{EscapeCandidate, IriStop, LineBreak, StringStop},
};
use core::ops::RangeInclusive;
use std::vec::Vec;

/// The back ends over one byte set, and the reference they agree with.
pub(crate) struct Comparison {
    /// The name of the set.
    set: &'static str,
    /// The scalar reference.
    pub(crate) reference: Find,
    /// Every back end that the target has, by name.
    back_ends: Vec<(&'static str, Find)>,
}

impl Comparison {
    /// The comparison over `S`, which is called `set`.
    fn of<S: ByteSet>(set: &'static str) -> Comparison {
        Comparison {
            set,
            reference: scalar::find::<S>,
            back_ends: back_ends::<S>(),
        }
    }

    /// The back ends by name, `dispatch` included.
    #[cfg(test)]
    pub(crate) fn back_ends(&self) -> &[(&'static str, Find)] {
        &self.back_ends
    }

    /// Whether `byte` is in the set.
    #[cfg(test)]
    pub(crate) fn holds(&self, byte: u8) -> bool {
        (self.reference)(&[byte]).is_some()
    }

    /// Checks that every back end finds `expected` in `bytes`.
    #[track_caller]
    pub(crate) fn assert_finds(&self, bytes: &[u8], expected: Option<usize>) {
        for (name, find) in &self.back_ends {
            assert_eq!(find(bytes), expected, "{name} over {} in {bytes:?}", self.set);
        }
    }

    /// Checks that every back end finds in `bytes` what the reference finds.
    #[track_caller]
    pub(crate) fn assert_agrees(&self, bytes: &[u8]) {
        self.assert_finds(bytes, (self.reference)(bytes));
    }
}

/// A set that no search uses, whose ranges have bounds on both sides of `0x80`.
struct HighRanges;

impl ByteSet for HighRanges {
    const MEMBERS: &'static [RangeInclusive<u8>] = &[0x10..=0x2F, 0x60..=0x7F, 0x90..=0xC1, 0xF8..=0xFE];
}

/// The comparison over each byte set of the crate, and over [`HighRanges`].
pub(crate) fn every_set() -> [Comparison; 6] {
    [
        Comparison::of::<IriStop>("IriStop"),
        Comparison::of::<StringStop>("StringStop"),
        Comparison::of::<LineBreak>("LineBreak"),
        Comparison::of::<EscapeCandidate>("EscapeCandidate"),
        Comparison::of::<LabelStop>("LabelStop"),
        Comparison::of::<HighRanges>("HighRanges"),
    ]
}
