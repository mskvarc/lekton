//! The reference that every back end agrees with, one byte at a time.

use crate::byte_set::{ByteSet, holds};

/// The index of the first byte of `bytes` in `S`.
#[inline]
pub(crate) fn find<S: ByteSet>(bytes: &[u8]) -> Option<usize> {
    bytes.iter().position(|&byte| holds(S::MEMBERS, byte))
}
