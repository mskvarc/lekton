//! Hashes that were computed before.

use crate::{
    canonicalization::{identifier::Identifier, neighbours::Relation},
    digest::Digest,
};
use alloc::{vec, vec::Vec};

/// The greatest number of hashes that are kept, which limits the memory to a few megabytes. A `u16` can name each place.
const MOST_SLOTS: usize = 1 << u16::BITS;

/// A large odd number that spreads keys which differ little.
const SPREAD: u64 = 0x9E37_79B9_7F4A_7C15;

/// Everything that the input of the Hash Related Blank Node algorithm (section 4.7) depends on.
///
/// The place of a key decides which hashes are kept, and with that how many steps a canonicalization takes. The numbers have 64
/// bits on every platform, so that a budget suffices for the same datasets on all of them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Key([u64; 3]);

impl Key {
    /// The key for a related node that has an identifier.
    pub(super) const fn named(relation: Relation, identifier: Identifier) -> Key {
        let (sort, number) = match identifier {
            Identifier::Temporary(number) => (0, number),
            Identifier::Canonical(number) => (1, number),
        };
        Key([relation.index() as u64, sort, number as u64])
    }

    /// The key for a related node that has none. `group` stands for its first degree hash.
    pub(super) const fn unnamed(relation: Relation, group: usize) -> Key {
        Key([relation.index() as u64, 2, group as u64])
    }

    /// A number that differs for most keys, also for those that differ little.
    fn spread(self) -> u16 {
        let mixed = self.0.iter().fold(0_u64, |mixed, part| (mixed.rotate_left(23) ^ part).wrapping_mul(SPREAD));
        // The high digits of a product are the best spread ones.
        let [high, low, ..] = mixed.to_be_bytes();
        u16::from_be_bytes([high, low])
    }
}

/// A limited number of hashes, each with the key of its input. A new one takes the place of another one now and then.
#[derive(Debug)]
pub(super) struct Memo {
    /// The hashes, each at the only place where its key can be.
    slots: Vec<Option<(Key, Digest)>>,
}

impl Memo {
    /// Room for about as many hashes.
    pub(super) fn new(count: usize) -> Memo {
        Memo {
            slots: vec![None; count.clamp(1, MOST_SLOTS).next_power_of_two()],
        }
    }

    /// The hash for a key, if it is still there.
    pub(super) fn get(&self, key: Key) -> Option<Digest> {
        let (found, digest) = (*self.slots.get(self.place(key))?)?;
        (found == key).then_some(digest)
    }

    /// Keeps a hash.
    pub(super) fn put(&mut self, key: Key, digest: Digest) {
        let place = self.place(key);
        if let Some(slot) = self.slots.get_mut(place) {
            *slot = Some((key, digest));
        }
    }

    /// The place of a key.
    fn place(&self, key: Key) -> usize {
        // The number of slots is a power of two.
        usize::from(key.spread()) & (self.slots.len() - 1)
    }
}

#[cfg(test)]
mod tests;
