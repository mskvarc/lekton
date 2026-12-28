//! The portable back end, which tests the eight bytes of a `u64` at once.

#[cfg(any(test, lekton_fuzzing))]
use crate::kernel::Find;
use crate::{
    byte_set::ByteSet,
    kernel::{scalar, search},
};

/// Bit 0 of every byte of a word.
const ONES: u64 = 0x0101_0101_0101_0101;
/// Bit 7 of every byte of a word, which is where the tests below leave their answer.
const HIGH: u64 = 0x80 * ONES;

/// The index of the first byte of `bytes` in `S`.
#[inline]
pub(super) fn find<S: ByteSet>(bytes: &[u8]) -> Option<usize> {
    search(bytes, |block| first(members::<S>(u64::from_le_bytes(*block))), shorter::<S>)
}

/// The index of the first byte in `S` of fewer than 8 bytes. From 4 bytes on, the low half of the word holds the first
/// four and the high half the last four, which overlap them.
#[inline]
fn shorter<S: ByteSet>(bytes: &[u8]) -> Option<usize> {
    let (Some(head), Some(tail)) = (bytes.first_chunk::<4>(), bytes.last_chunk::<4>()) else {
        return scalar::find::<S>(bytes);
    };
    let word = u64::from(u32::from_le_bytes(*head)) | u64::from(u32::from_le_bytes(*tail)) << 32;
    first(members::<S>(word)).map(|at| if at < 4 { at } else { bytes.len() + at - 8 })
}

/// The index of the lowest byte of a word whose bit 7 is set in `mask`.
#[inline]
const fn first(mask: u64) -> Option<usize> {
    if mask == 0 { None } else { Some((mask.trailing_zeros() / 8) as usize) }
}

/// Bit 7 of each byte of `word` that is in `S`. A byte above the first member can be marked without being one.
#[inline]
fn members<S: ByteSet>(word: u64) -> u64 {
    let mut found = 0;
    for range in S::MEMBERS {
        let (low, high) = (*range.start(), *range.end());
        found |= if low == high { equal(word, low) } else { between(word, low, high) };
    }
    found & HIGH
}

/// Bit 7 of each byte of `word` that equals `byte`. The subtraction borrows only out of a byte that does, so the lowest
/// marked byte is exact.
#[inline]
const fn equal(word: u64, byte: u8) -> u64 {
    let difference = word ^ (byte as u64 * ONES);
    difference.wrapping_sub(ONES) & !difference
}

/// Bit 7 of each byte of `word` from `low` to `high`, exact in every byte.
#[inline]
const fn between(word: u64, low: u8, high: u8) -> u64 {
    if high == u8::MAX {
        at_least(word, low)
    } else {
        at_least(word, low) & !at_least(word, high + 1)
    }
}

/// Bit 7 of each byte of `word` that is at least `bound`. The sum of the low seven bits and a constant of at most `0x80`
/// stays within its byte.
#[inline]
const fn at_least(word: u64, bound: u8) -> u64 {
    let reaches = (word & !HIGH) + (0x80 - (bound & 0x7F) as u64) * ONES;
    if bound < 0x80 { reaches | word } else { reaches & word }
}

/// This back end by its name, which every target has.
#[cfg(any(test, lekton_fuzzing))]
pub(super) const fn back_ends<S: ByteSet>() -> [(&'static str, Find); 1] {
    [("words", find::<S>)]
}
