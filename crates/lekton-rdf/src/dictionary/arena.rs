//! Texts stored one after the other.

use crate::dictionary::{
    growth,
    limit::{Full, Limit},
};
use alloc::{string::String, vec::Vec};
use core::{iter::FusedIterator, slice};

/// Texts that are found by the index they were added at. Each costs its bytes and one offset.
#[derive(Clone, Default)]
pub(crate) struct Arena {
    /// All texts, without anything between them.
    text: String,
    /// Where each text ends. It starts where the one before it ends.
    ends: Vec<u32>,
}

impl Arena {
    /// The number of texts.
    pub(crate) const fn len(&self) -> usize {
        self.ends.len()
    }

    /// The text that was added at `index`.
    pub(crate) fn get(&self, index: u32) -> Option<&str> {
        let index = index as usize;
        let end = *self.ends.get(index)?;
        let start = match index.checked_sub(1) {
            Some(before) => *self.ends.get(before)?,
            None => 0,
        };
        self.text.get(start as usize..end as usize)
    }

    /// The texts in the order they were added.
    pub(crate) fn iter(&self) -> Texts<'_> {
        Texts {
            text: &self.text,
            start: 0,
            ends: self.ends.iter(),
        }
    }

    /// Adds a text and returns its index.
    pub(crate) fn push(&mut self, text: &str, limit: Limit) -> Result<u32, Full> {
        let index = limit.next_index(self.ends.len())?;
        let end = limit.end_of_text(self.text.len(), text.len())?;
        growth::push_text(&mut self.text, text);
        growth::push(&mut self.ends, end);
        Ok(index)
    }

    /// Gives back the free room of both buffers.
    pub(crate) fn shrink_to_fit(&mut self) {
        self.text.shrink_to_fit();
        self.ends.shrink_to_fit();
    }

    /// The bytes that are allocated and hold nothing.
    #[cfg(test)]
    pub(crate) const fn free_room(&self) -> usize {
        self.text.capacity() - self.text.len() + (self.ends.capacity() - self.ends.len()) * size_of::<u32>()
    }
}

/// The texts of an [`Arena`] in the order they were added.
#[derive(Clone)]
pub(crate) struct Texts<'a> {
    /// All texts.
    text: &'a str,
    /// Where the next text starts.
    start: u32,
    /// Where each text that is left ends.
    ends: slice::Iter<'a, u32>,
}

impl<'a> Iterator for Texts<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let end = *self.ends.next()?;
        let text = self.text.get(self.start as usize..end as usize);
        self.start = end;
        text
    }
}

impl FusedIterator for Texts<'_> {}
