//! The search for the first byte of a [`ByteSet`], with one back end per vector unit.
//!
//! [`find`] runs the back end of the target. That is NEON on little-endian `aarch64`, and on `x86_64` AVX2 where the
//! target enables it or `std` detects it, else SSE2. Every other target, and every target with `--cfg lekton_scalar`,
//! takes 64-bit words.

#[cfg(all(not(lekton_scalar), target_arch = "aarch64", target_endian = "little", target_feature = "neon"))]
mod aarch64;
#[cfg(any(
    all(not(lekton_scalar), target_arch = "aarch64", target_endian = "little", target_feature = "neon"),
    all(not(lekton_scalar), target_arch = "x86_64", target_feature = "sse2"),
))]
mod nibble_tables;
pub(crate) mod scalar;
mod words;
#[cfg(all(not(lekton_scalar), target_arch = "x86_64", target_feature = "sse2"))]
mod x86_64;

use crate::byte_set::ByteSet;
#[cfg(all(not(lekton_scalar), target_arch = "aarch64", target_endian = "little", target_feature = "neon"))]
use crate::kernel::aarch64 as target;
#[cfg(not(any(
    all(not(lekton_scalar), target_arch = "aarch64", target_endian = "little", target_feature = "neon"),
    all(not(lekton_scalar), target_arch = "x86_64", target_feature = "sse2"),
)))]
use crate::kernel::words as target;
#[cfg(all(not(lekton_scalar), target_arch = "x86_64", target_feature = "sse2"))]
use crate::kernel::x86_64 as target;
#[cfg(any(test, lekton_fuzzing))]
use core::iter;
#[cfg(any(test, lekton_fuzzing))]
use std::vec::Vec;

/// The index of the first byte of `bytes` in `S`, by the back end of the target.
#[inline]
pub(crate) fn find<S: ByteSet>(bytes: &[u8]) -> Option<usize> {
    target::find::<S>(bytes)
}

/// A back end over one byte set.
#[cfg(any(test, lekton_fuzzing))]
pub(crate) type Find = fn(&[u8]) -> Option<usize>;

/// Every back end over `S` that this CPU runs, by name. `dispatch` is [`find`], which picks one of them.
#[cfg(any(test, lekton_fuzzing))]
pub(crate) fn back_ends<S: ByteSet>() -> Vec<(&'static str, Find)> {
    let dispatch: (&str, Find) = ("dispatch", find::<S>);
    iter::once(dispatch).chain(target::back_ends::<S>()).collect()
}

/// The index of the first match in `bytes`, where `first_in` finds the first match in a block of `N` bytes and `shorter`
/// searches input shorter than one block.
///
/// The last block overlaps the one before it, whose bytes are known not to match, so no input of `N` bytes or more has a
/// tail that needs another search.
#[inline]
fn search<const N: usize>(bytes: &[u8], first_in: impl Fn(&[u8; N]) -> Option<usize>, shorter: impl Fn(&[u8]) -> Option<usize>) -> Option<usize> {
    let Some(last) = bytes.last_chunk::<N>() else {
        return shorter(bytes);
    };
    #[cfg(test)]
    tests::BLOCK.set(N);
    let (blocks, rest) = bytes.as_chunks::<N>();
    for (index, block) in blocks.iter().enumerate() {
        if let Some(at) = first_in(block) {
            return Some(index * N + at);
        }
    }
    if rest.is_empty() {
        return None;
    }
    first_in(last).map(|at| bytes.len() - N + at)
}

#[cfg(test)]
mod tests;
