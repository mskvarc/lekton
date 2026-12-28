//! Every back end, compared with the scalar one.

use crate::comparison::{Comparison, every_set};
use proptest::{
    collection::vec,
    prelude::{ProptestConfig, any},
    proptest,
};
use std::{cell::Cell, thread_local, vec::Vec};

/// The widest block of a back end, which is the number of alignments that can differ.
const WIDEST: usize = 32;

thread_local! {
    /// The number of bytes in a block of the last search on this thread that read whole blocks.
    pub(super) static BLOCK: Cell<usize> = const { Cell::new(0) };
}

/// Longer than two of the widest blocks and a part of each narrower one.
const SEVERAL_BLOCKS: usize = 2 * WIDEST + 16 + 8 + 4 + 3;

/// Bytes that start at a multiple of [`WIDEST`].
#[repr(align(32))]
struct Aligned([u8; 1024 + WIDEST]);

/// A fixed sequence of numbers that looks random (`SplitMix64`).
struct Numbers(u64);

impl Numbers {
    /// The next number.
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (self.0 ^ self.0 >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ mixed >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ mixed >> 31
    }

    /// One of `items`.
    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[usize::try_from(self.next() % items.len() as u64).unwrap()]
    }
}

/// The bytes inside and outside the set of `comparison`.
fn members_and_others(comparison: &Comparison) -> (Vec<u8>, Vec<u8>) {
    (0..=u8::MAX).partition(|&byte| comparison.holds(byte))
}

/// The back ends that this CPU runs, each with the number of bytes in its block, found without asking the dispatcher.
fn back_ends_of_this_cpu() -> Vec<(&'static str, usize)> {
    let simd = !cfg!(lekton_scalar);
    let neon = simd && cfg!(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"));
    let sse2 = simd && cfg!(all(target_arch = "x86_64", target_feature = "sse2"));
    #[cfg(target_arch = "x86_64")]
    let detected = cfg!(feature = "std") && std::is_x86_feature_detected!("avx2");
    #[cfg(not(target_arch = "x86_64"))]
    let detected = false;
    let avx2 = sse2 && (cfg!(target_feature = "avx2") || detected);
    [("words", 8, true), ("neon", 16, neon), ("sse2", 16, sse2), ("avx2", 32, avx2)]
        .into_iter()
        .filter_map(|(name, width, runs)| runs.then_some((name, width)))
        .collect()
}

#[test]
fn every_back_end_that_the_cpu_runs_is_compared() {
    let expected: Vec<&str> = [("dispatch", 0)].into_iter().chain(back_ends_of_this_cpu()).map(|(name, _)| name).collect();
    for comparison in every_set() {
        let names: Vec<&str> = comparison.back_ends().iter().map(|&(name, _)| name).collect();
        assert_eq!(names, expected);
    }
}

#[test]
fn the_dispatcher_takes_the_widest_back_end_whose_block_fits_the_input() {
    let widths: Vec<usize> = back_ends_of_this_cpu().into_iter().map(|(_, width)| width).collect();
    for comparison in every_set() {
        let (_, dispatch) = comparison.back_ends()[0];
        let (_, others) = members_and_others(&comparison);
        for length in [8, 15, 16, 17, 31, 32, 33, SEVERAL_BLOCKS] {
            let bytes = std::vec![others[0]; length];
            BLOCK.set(0);
            assert_eq!(dispatch(&bytes), None);
            let widest = widths.iter().copied().filter(|&width| width <= length).max();
            assert_eq!(Some(BLOCK.get()), widest, "{length} bytes");
        }
    }
}

/// Checks every back end on `bytes` at every alignment.
fn check_every_alignment(comparison: &Comparison, buffer: &mut Aligned, bytes: &[u8]) {
    let step = if cfg!(miri) { 11 } else { 1 };
    let expected = (comparison.reference)(bytes);
    for offset in (0..WIDEST).step_by(step) {
        let place = &mut buffer.0[offset..offset + bytes.len()];
        place.copy_from_slice(bytes);
        comparison.assert_finds(place, expected);
    }
}

#[test]
fn back_ends_agree_at_every_length_and_every_alignment() {
    let step = if cfg!(miri) { 341 } else { 1 };
    let mut buffer = Aligned([0; 1024 + WIDEST]);
    let mut numbers = Numbers(0);
    for comparison in every_set() {
        let (members, others) = members_and_others(&comparison);
        for length in (0..=1024_usize).step_by(step) {
            let mut bytes: Vec<u8> = (0..length).map(|_| numbers.pick(&others)).collect();
            check_every_alignment(&comparison, &mut buffer, &bytes);
            // The first member somewhere, with arbitrary bytes after it.
            if let Some(last) = bytes.last_mut() {
                *last = numbers.pick(&members);
                check_every_alignment(&comparison, &mut buffer, &bytes);
                let first = usize::try_from(numbers.next() % length as u64).unwrap();
                bytes[first] = numbers.pick(&members);
                bytes[first + 1..].fill_with(|| numbers.next().to_le_bytes()[0]);
                check_every_alignment(&comparison, &mut buffer, &bytes);
            }
        }
    }
}

#[test]
fn back_ends_find_the_first_member_at_every_index_of_every_short_length() {
    let step = if cfg!(miri) { 13 } else { 1 };
    let mut numbers = Numbers(1);
    for comparison in every_set() {
        let (members, others) = members_and_others(&comparison);
        for length in (1..=SEVERAL_BLOCKS).step_by(step) {
            for first in (0..length).step_by(step) {
                let mut bytes: Vec<u8> = (0..length).map(|_| numbers.pick(&others)).collect();
                bytes[first] = numbers.pick(&members);
                comparison.assert_finds(&bytes, Some(first));
                bytes[first..].fill(numbers.pick(&members));
                comparison.assert_finds(&bytes, Some(first));
            }
        }
    }
}

#[test]
fn back_ends_tell_every_byte_value_apart_at_every_index_of_a_block() {
    let step = if cfg!(miri) { 23 } else { 1 };
    for comparison in every_set() {
        let (_, others) = members_and_others(&comparison);
        for length in [7, 15, 31, SEVERAL_BLOCKS] {
            for index in (0..length).step_by(step) {
                for byte in (0..=u8::MAX).step_by(step) {
                    // The neighbours are the highest byte outside the set, so a carry between bytes shows.
                    let mut bytes = std::vec![others[others.len() - 1]; length];
                    bytes[index] = byte;
                    comparison.assert_finds(&bytes, comparison.holds(byte).then_some(index));
                }
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: if cfg!(miri) { 4 } else { 2048 }, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn back_ends_agree_on_arbitrary_bytes(bytes in vec(any::<u8>(), 0..=1024)) {
        // From each of the first bytes on, because a member stands early in arbitrary bytes.
        for start in (0..=bytes.len().min(WIDEST)).step_by(if cfg!(miri) { 11 } else { 1 }) {
            for comparison in every_set() {
                comparison.assert_agrees(&bytes[start..]);
            }
        }
    }
}

#[cfg(all(unix, not(miri)))]
mod guard_page;
