//! The literals of a dictionary.

use crate::{
    TermId,
    TermKind,
    dictionary::{
        arena::Arena,
        growth,
        hashing::Hashing,
        index_table::IndexTable,
        limit::{Full, Limit},
    },
};
use alloc::vec::Vec;

/// Distinct literals, found by their index and by their parts.
#[derive(Clone, Default)]
pub(crate) struct Literals {
    /// The lexical forms in the order they were added.
    lexical_forms: Arena,
    /// What each lexical form is read as.
    readings: Vec<PackedReading>,
    /// The index of each literal, placed by the hash of its parts.
    table: IndexTable,
}

/// What a lexical form is read as.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Reading {
    /// A value of a datatype, which is an IRI. [`Reading::of_datatype`] checks that.
    Datatype(TermId),
    /// Text in a language, given by the index of its tag.
    Language(u32),
}

impl Reading {
    /// The reading as a value of `datatype`, or `None` if that is not an IRI.
    pub(crate) fn of_datatype(datatype: TermId) -> Option<Reading> {
        datatype.is_iri().then_some(Reading::Datatype(datatype))
    }
}

/// A [`Reading`] in the space of one id. A language takes the id of the literal with its index, because the id of a
/// datatype is that of an IRI.
#[derive(Clone, Copy, PartialEq, Eq)]
struct PackedReading(TermId);

impl PackedReading {
    /// Packs a reading, or gives `None` if no id is left for the language.
    fn new(reading: Reading) -> Option<PackedReading> {
        let id = match reading {
            Reading::Datatype(datatype) => Some(datatype),
            Reading::Language(index) => TermId::new(TermKind::Literal, index),
        };
        id.map(PackedReading)
    }

    /// The reading that was packed.
    const fn unpack(self) -> Reading {
        if self.0.is_iri() {
            Reading::Datatype(self.0)
        } else {
            Reading::Language(self.0.index())
        }
    }
}

impl Literals {
    /// The number of literals.
    pub(crate) const fn len(&self) -> usize {
        self.lexical_forms.len()
    }

    /// The parts of the literal at `index`.
    pub(crate) fn literal(&self, index: u32) -> Option<(&str, Reading)> {
        let lexical = self.lexical_forms.get(index)?;
        let reading = self.readings.get(index as usize)?;
        Some((lexical, reading.unpack()))
    }

    /// The parts of each literal in the order they were added.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&str, Reading)> {
        self.lexical_forms.iter().zip(self.readings.iter().map(|reading| reading.unpack()))
    }

    /// The index of a literal that is here.
    pub(crate) fn index(&self, key: LiteralKey<'_>) -> Option<u32> {
        let is_same = |index: u32| self.readings.get(index as usize) == Some(&key.reading) && self.lexical_forms.get(index) == Some(key.lexical);
        self.table.find(key.hash, is_same)
    }

    /// Adds a literal that is not here and returns its index.
    pub(crate) fn push(&mut self, hashing: &Hashing, key: LiteralKey<'_>, limit: Limit) -> Result<u32, Full> {
        let index = self.lexical_forms.push(key.lexical, limit)?;
        growth::push(&mut self.readings, key.reading);
        let (lexical_forms, readings) = (&self.lexical_forms, &self.readings);
        self.table.insert(key.hash, index, |other| hash_of(hashing, lexical_forms, readings, other));
        Ok(index)
    }

    /// The index of a literal, which is added if it is not here.
    pub(crate) fn intern(&mut self, hashing: &Hashing, lexical: &str, reading: Reading, limit: Limit) -> Result<u32, Full> {
        let key = LiteralKey::new(hashing, lexical, reading).ok_or(Full)?;
        match self.index(key) {
            Some(index) => Ok(index),
            None => self.push(hashing, key, limit),
        }
    }

    /// Gives back the free room of the buffers.
    pub(crate) fn shrink_to_fit(&mut self, hashing: &Hashing) {
        self.lexical_forms.shrink_to_fit();
        self.readings.shrink_to_fit();
        let (lexical_forms, readings) = (&self.lexical_forms, &self.readings);
        self.table.shrink_to_fit(|index| hash_of(hashing, lexical_forms, readings, index));
    }

    /// The bytes that are allocated and hold nothing.
    #[cfg(test)]
    pub(crate) fn free_room(&self) -> usize {
        self.table.free_room() + self.lexical_forms.free_room() + (self.readings.capacity() - self.readings.len()) * size_of::<PackedReading>()
    }
}

/// The hash of the literal at `index`.
fn hash_of(hashing: &Hashing, lexical_forms: &Arena, readings: &[PackedReading], index: u32) -> u64 {
    let reading = readings.get(index as usize).map(|reading| reading.0.to_bits());
    hashing.numbered_text(lexical_forms.get(index).zip(reading))
}

/// The parts of a literal with their hash, so that a search and the addition after it hash them only once.
#[derive(Clone, Copy)]
pub(crate) struct LiteralKey<'a> {
    /// The lexical form.
    lexical: &'a str,
    /// What it is read as.
    reading: PackedReading,
    /// The hash of both under the seeds that go with the literals.
    hash: u64,
}

impl<'a> LiteralKey<'a> {
    /// Hashes the parts of a literal, or gives `None` if no id is left for its language.
    pub(crate) fn new(hashing: &Hashing, lexical: &'a str, reading: Reading) -> Option<LiteralKey<'a>> {
        let reading = PackedReading::new(reading)?;
        let hash = hashing.numbered_text(Some((lexical, reading.0.to_bits())));
        Some(LiteralKey { lexical, reading, hash })
    }
}
