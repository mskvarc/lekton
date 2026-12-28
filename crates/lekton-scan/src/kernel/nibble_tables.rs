//! The tables of a byte set for the back ends with a table lookup.

use crate::byte_set::{ByteSet, holds};
use core::ops::RangeInclusive;

/// Two tables that a byte looks its two halves up in. The byte is a member when the two entries share a bit.
///
/// Each bit stands for the high halves that make members with the same low halves. A set has at most eight such groups,
/// which the evaluation of the tables checks.
pub(super) struct NibbleTables {
    /// For each low half, the groups it makes a member with.
    pub(super) low: [u8; 16],
    /// For each high half, its group, or no bit where it makes no member.
    pub(super) high: [u8; 16],
}

impl NibbleTables {
    /// The tables of `S`.
    pub(super) const fn of<S: ByteSet>() -> NibbleTables {
        // A table is a number here, with the entry of the half `n` in its byte `n`.
        let mut low = 0;
        let mut high = 0;
        let mut next_group: u128 = 1;
        let mut half = 0;
        while half < 16 {
            let row = low_halves(S::MEMBERS, half);
            let mut same = 0;
            while low_halves(S::MEMBERS, same) != row {
                same += 1;
            }
            let group = if row == 0 {
                0
            } else if same < half {
                high >> (8 * same) & 0xFF
            } else {
                assert!(next_group <= 0x80, "a byte set has at most eight groups of high halves");
                let group = next_group;
                next_group <<= 1;
                group
            };
            low |= row * group;
            high |= group << (8 * half);
            half += 1;
        }
        NibbleTables {
            low: low.to_le_bytes(),
            high: high.to_le_bytes(),
        }
    }
}

/// The low halves that make a member with the high half `high`, as a 1 in the byte of each.
const fn low_halves(members: &[RangeInclusive<u8>], high: u8) -> u128 {
    let mut halves: u128 = 0;
    let mut low = 0;
    while low < 16 {
        if holds(members, high << 4 | low) {
            halves |= 1 << (8 * low);
        }
        low += 1;
    }
    halves
}
