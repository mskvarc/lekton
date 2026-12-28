//! The AVX2 back end, a table lookup on 32 bytes at once.

use crate::{
    byte_set::ByteSet,
    kernel::{
        nibble_tables::NibbleTables,
        search,
        x86_64::sse2::{self, load},
    },
};
use core::arch::x86_64::{
    __m256i,
    _mm256_and_si256,
    _mm256_broadcastsi128_si256,
    _mm256_cmpeq_epi8,
    _mm256_loadu_si256,
    _mm256_movemask_epi8,
    _mm256_set1_epi8,
    _mm256_setzero_si256,
    _mm256_shuffle_epi8,
    _mm256_srli_epi16,
};

/// The index of the first byte of `bytes` in `S`.
#[inline]
#[target_feature(enable = "avx2")]
pub(super) fn find<S: ByteSet>(bytes: &[u8]) -> Option<usize> {
    search(bytes, |block| first_in::<S>(block), |bytes| sse2::find::<S>(bytes))
}

/// The index of the first byte of `block` in `S`.
#[inline]
#[target_feature(enable = "avx2")]
fn first_in<S: ByteSet>(block: &[u8; 32]) -> Option<usize> {
    let tables = const { &NibbleTables::of::<S>() };
    let bytes = load_wide(block);
    let half = _mm256_set1_epi8(0x0F);
    // The lookup works within each half of the vector, so both halves hold the table.
    let low = _mm256_shuffle_epi8(_mm256_broadcastsi128_si256(load(&tables.low)), _mm256_and_si256(bytes, half));
    let high = _mm256_shuffle_epi8(
        _mm256_broadcastsi128_si256(load(&tables.high)),
        _mm256_and_si256(_mm256_srli_epi16::<4>(bytes), half),
    );
    let others = _mm256_cmpeq_epi8(_mm256_and_si256(low, high), _mm256_setzero_si256());
    let at = _mm256_movemask_epi8(others).trailing_ones();
    if at < 32 { Some(at as usize) } else { None }
}

/// `block` as a vector, by one load.
#[inline]
#[target_feature(enable = "avx2")]
fn load_wide(block: &[u8; 32]) -> __m256i {
    #[expect(unsafe_code, reason = "the load reads the 32 bytes that `block` borrows")]
    // SAFETY: `block` is valid for reads of 32 bytes, and the load takes any alignment.
    unsafe {
        _mm256_loadu_si256(block.as_ptr().cast())
    }
}
