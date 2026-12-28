//! How the buffers of a dictionary grow.
//!
//! An empty buffer starts with room for the terms of a small document. After that a `Vec` would double, which leaves it half
//! empty just after it grew. That is right for a small buffer. A large one grows by a fraction, which bounds the free room and
//! still copies each byte only a constant number of times on average.

use alloc::{string::String, vec::Vec};

/// The most bytes that a buffer can have. A `Vec` or a `String` panics when it is asked for more.
pub(super) const MOST_BYTES: usize = isize::MAX.unsigned_abs();

/// The number of bytes from which on a buffer counts as large.
const LARGE: usize = 1 << 16;

/// A large buffer grows by one part in this many.
const FRACTION: usize = 8;

/// The number of terms that an empty buffer or table gets room for.
pub(super) const FIRST_TERMS: usize = 14;

/// The number of bytes that an empty buffer for texts gets.
const FIRST_BYTES: usize = 512;

/// How much room a full buffer gets before it takes `added` more items of `size` bytes, or `None` if it has the room already
/// or is small. The buffer does not pass [`MOST_BYTES`] with it.
const fn step(length: usize, capacity: usize, added: usize, size: usize) -> Option<usize> {
    if capacity - length >= added || capacity.saturating_mul(size) < LARGE {
        return None;
    }
    let fraction = capacity / FRACTION;
    let room = if fraction > added { fraction } else { added };
    let most = (MOST_BYTES / size).saturating_sub(length);
    Some(if room < most { room } else { most })
}

/// Adds an item.
pub(super) fn push<T>(items: &mut Vec<T>, item: T) {
    if items.capacity() == 0 {
        items.reserve_exact(FIRST_TERMS);
    } else if let Some(room) = step(items.len(), items.capacity(), 1, size_of::<T>()) {
        items.reserve_exact(room);
    }
    items.push(item);
}

/// Adds a text.
pub(super) fn push_text(texts: &mut String, text: &str) {
    if texts.capacity() == 0 {
        texts.reserve_exact(text.len().max(FIRST_BYTES));
    } else if let Some(room) = step(texts.len(), texts.capacity(), text.len(), 1) {
        texts.reserve_exact(room);
    }
    texts.push_str(text);
}

#[cfg(test)]
mod tests;
