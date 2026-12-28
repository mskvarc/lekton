//! A set of texts that gives each a number.

use crate::dictionary::{
    arena::{Arena, Texts},
    hashing::Hashing,
    index_table::IndexTable,
    limit::{Full, Limit},
};

/// Distinct texts, found by their index and by themselves.
#[derive(Clone, Default)]
pub(crate) struct TextSet {
    /// The texts in the order they were added.
    texts: Arena,
    /// The index of each text, placed by the hash of the text.
    table: IndexTable,
}

impl TextSet {
    /// The number of texts.
    pub(crate) const fn len(&self) -> usize {
        self.texts.len()
    }

    /// The text at `index`.
    pub(crate) fn text(&self, index: u32) -> Option<&str> {
        self.texts.get(index)
    }

    /// The texts in the order they were added.
    pub(crate) fn iter(&self) -> Texts<'_> {
        self.texts.iter()
    }

    /// The index of a text that is here.
    pub(crate) fn index(&self, key: TextKey<'_>) -> Option<u32> {
        self.table.find(key.hash, |index| self.texts.get(index) == Some(key.text))
    }

    /// Adds a text that is not here and returns its index.
    pub(crate) fn push(&mut self, hashing: &Hashing, key: TextKey<'_>, limit: Limit) -> Result<u32, Full> {
        let index = self.texts.push(key.text, limit)?;
        let texts = &self.texts;
        self.table.insert(key.hash, index, |other| hashing.text(texts.get(other)));
        Ok(index)
    }

    /// The index of a text, which is added if it is not here.
    pub(crate) fn intern(&mut self, hashing: &Hashing, text: &str, limit: Limit) -> Result<u32, Full> {
        let key = TextKey::new(hashing, text);
        match self.index(key) {
            Some(index) => Ok(index),
            None => self.push(hashing, key, limit),
        }
    }

    /// Gives back the free room of the buffers.
    pub(crate) fn shrink_to_fit(&mut self, hashing: &Hashing) {
        self.texts.shrink_to_fit();
        let texts = &self.texts;
        self.table.shrink_to_fit(|index| hashing.text(texts.get(index)));
    }

    /// The bytes that are allocated and hold nothing.
    #[cfg(test)]
    pub(crate) fn free_room(&self) -> usize {
        self.texts.free_room() + self.table.free_room()
    }
}

/// A text with its hash, so that a search and the addition after it hash the text only once.
#[derive(Clone, Copy)]
pub(crate) struct TextKey<'a> {
    /// The text.
    text: &'a str,
    /// Its hash under the seeds that go with the set.
    hash: u64,
}

impl<'a> TextKey<'a> {
    /// Hashes a text.
    pub(crate) fn new(hashing: &Hashing, text: &'a str) -> TextKey<'a> {
        TextKey {
            text,
            hash: hashing.text(Some(text)),
        }
    }
}
