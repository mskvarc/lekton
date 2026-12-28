//! The SSE2 back end, which compares 16 bytes with each range of the set.

use crate::{
    byte_set::ByteSet,
    kernel::{search, words},
};
use core::arch::x86_64::{
    __m128i,
    _mm_cmpeq_epi8,
    _mm_loadu_si128,
    _mm_min_epu8,
    _mm_movemask_epi8,
    _mm_or_si128,
    _mm_set1_epi8,
    _mm_setzero_si128,
    _mm_sub_epi8,
};

/// The index of the first byte of `bytes` in `S`.
#[inline]
#[target_feature(enable = "sse2")]
pub(super) fn find<S: ByteSet>(bytes: &[u8]) -> Option<usize> {
    search(bytes, |block| first_in::<S>(block), words::find::<S>)
}

/// The index of the first byte of `block` in `S`.
#[inline]
#[target_feature(enable = "sse2")]
fn first_in<S: ByteSet>(block: &[u8; 16]) -> Option<usize> {
    let bytes = load(block);
    let mut members = _mm_setzero_si128();
    for range in S::MEMBERS {
        members = _mm_or_si128(members, within(bytes, *range.start(), *range.end()));
    }
    let mask = _mm_movemask_epi8(members);
    if mask == 0 { None } else { Some(mask.trailing_zeros() as usize) }
}

/// `0xFF` in each byte of `bytes` from `low` to `high`, and 0 in the others.
#[inline]
#[target_feature(enable = "sse2")]
fn within(bytes: __m128i, low: u8, high: u8) -> __m128i {
    if low == high {
        return _mm_cmpeq_epi8(bytes, _mm_set1_epi8(low.cast_signed()));
    }
    let offsets = _mm_sub_epi8(bytes, _mm_set1_epi8(low.cast_signed()));
    _mm_cmpeq_epi8(_mm_min_epu8(offsets, _mm_set1_epi8((high - low).cast_signed())), offsets)
}

/// `block` as a vector, by one load.
#[inline]
#[target_feature(enable = "sse2")]
pub(super) fn load(block: &[u8; 16]) -> __m128i {
    #[expect(unsafe_code, reason = "the load reads the 16 bytes that `block` borrows")]
    // SAFETY: `block` is valid for reads of 16 bytes, and the load takes any alignment.
    unsafe {
        _mm_loadu_si128(block.as_ptr().cast())
    }
}
