//! The NEON back end, a table lookup on 16 bytes at once.

mod nibble_tables;

#[cfg(any(test, lekton_fuzzing))]
use crate::kernel::Find;
use crate::{
    byte_set::ByteSet,
    kernel::{aarch64::nibble_tables::NibbleTables, search, words},
};
use core::arch::aarch64::{
    uint8x16_t,
    vandq_u8,
    vdupq_n_u8,
    vget_lane_u64,
    vld1q_u8,
    vqtbl1q_u8,
    vreinterpret_u64_u8,
    vreinterpretq_u16_u8,
    vshrn_n_u16,
    vshrq_n_u8,
    vtstq_u8,
};

/// The index of the first byte of `bytes` in `S`, by NEON from 16 bytes on.
#[inline]
pub(super) fn find<S: ByteSet>(bytes: &[u8]) -> Option<usize> {
    #[expect(unsafe_code, reason = "the module is compiled only where the target enables NEON")]
    // SAFETY: the `cfg` of this module requires NEON, the only feature that the function enables.
    unsafe {
        neon::<S>(bytes)
    }
}

/// The index of the first byte of `bytes` in `S`.
#[inline]
#[target_feature(enable = "neon")]
fn neon<S: ByteSet>(bytes: &[u8]) -> Option<usize> {
    search(bytes, |block| first_in::<S>(block), words::find::<S>)
}

/// The index of the first byte of `block` in `S`.
#[inline]
#[target_feature(enable = "neon")]
fn first_in<S: ByteSet>(block: &[u8; 16]) -> Option<usize> {
    let tables = const { &NibbleTables::of::<S>() };
    let bytes = load(block);
    let low = vqtbl1q_u8(load(&tables.low), vandq_u8(bytes, vdupq_n_u8(0x0F)));
    let high = vqtbl1q_u8(load(&tables.high), vshrq_n_u8::<4>(bytes));
    let members = vtstq_u8(low, high);
    // Four bits of the mask stand for one byte of the block.
    let mask = vget_lane_u64::<0>(vreinterpret_u64_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(members))));
    if mask == 0 { None } else { Some((mask.trailing_zeros() / 4) as usize) }
}

/// `block` as a vector, by one load.
#[inline]
#[target_feature(enable = "neon")]
fn load(block: &[u8; 16]) -> uint8x16_t {
    #[expect(unsafe_code, reason = "the load reads the 16 bytes that `block` borrows")]
    // SAFETY: `block` is valid for reads of 16 bytes, and the load takes any alignment.
    unsafe {
        vld1q_u8(block.as_ptr())
    }
}

/// The back ends of this target, by name.
#[cfg(any(test, lekton_fuzzing))]
pub(super) fn back_ends<S: ByteSet>() -> impl Iterator<Item = (&'static str, Find)> {
    let neon: (&str, Find) = ("neon", find::<S>);
    words::back_ends::<S>().into_iter().chain([neon])
}
