//! Values that are found by the number of a node, of a place or of a class.

use crate::iso::budget::Unfinished;
use alloc::{vec, vec::Vec};

/// A value for each number from 0 on.
#[derive(Debug)]
pub(super) struct Table<T>(Vec<T>);

impl<T: Copy> Table<T> {
    /// The same value for each of `length` numbers.
    pub(super) fn filled(value: T, length: u32) -> Table<T> {
        Table(vec![value; length as usize])
    }

    /// The number of values.
    pub(super) fn len(&self) -> Result<u32, Unfinished> {
        u32::try_from(self.0.len()).map_err(|_| Unfinished)
    }

    /// The value of a number.
    pub(super) fn get(&self, number: u32) -> Result<T, Unfinished> {
        self.0.get(number as usize).copied().ok_or(Unfinished)
    }

    /// The values of the numbers from `start` to the one before `end`.
    pub(super) fn range(&self, start: u32, end: u32) -> Result<&[T], Unfinished> {
        self.0.get(start as usize..end as usize).ok_or(Unfinished)
    }

    /// The value of a number, to be changed.
    pub(super) fn get_mut(&mut self, number: u32) -> Result<&mut T, Unfinished> {
        self.0.get_mut(number as usize).ok_or(Unfinished)
    }

    /// Adds the value of the next number.
    pub(super) fn push(&mut self, value: T) {
        self.0.push(value);
    }

    /// Takes away the value of the highest number.
    pub(super) fn pop(&mut self) -> Result<T, Unfinished> {
        self.0.pop().ok_or(Unfinished)
    }
}

impl<T> From<Vec<T>> for Table<T> {
    fn from(values: Vec<T>) -> Table<T> {
        Table(values)
    }
}
