//! A lookup table that holds indexes.

use crate::dictionary::growth::FIRST_TERMS;
use hashbrown::HashTable;

/// The indexes of entries that are kept elsewhere, each placed by the hash of its entry. No entry is stored twice.
#[derive(Clone, Default)]
pub(super) struct IndexTable {
    /// The indexes.
    indexes: HashTable<u32>,
}

impl IndexTable {
    /// The index with this hash whose entry is the one that `is_entry` looks for.
    pub(super) fn find(&self, hash: u64, is_entry: impl Fn(u32) -> bool) -> Option<u32> {
        self.indexes.find(hash, |index| is_entry(*index)).copied()
    }

    /// Adds the index of an entry that is not here. `hash_of` gives the hash of the entry at any index.
    pub(super) fn insert(&mut self, hash: u64, index: u32, hash_of: impl Fn(u32) -> u64) {
        let hash_of = |index: &u32| hash_of(*index);
        if self.indexes.is_empty() {
            self.indexes.reserve(FIRST_TERMS, hash_of);
        }
        self.indexes.insert_unique(hash, index, hash_of);
    }

    /// Gives back the free room.
    pub(super) fn shrink_to_fit(&mut self, hash_of: impl Fn(u32) -> u64) {
        self.indexes.shrink_to_fit(|index| hash_of(*index));
    }

    /// The bytes that a table with only the room it needs would not have.
    #[cfg(test)]
    pub(super) fn free_room(&self) -> usize {
        let needed = HashTable::<u32>::with_capacity(self.indexes.len());
        self.indexes.allocation_size() - needed.allocation_size()
    }
}

#[cfg(test)]
mod tests;
