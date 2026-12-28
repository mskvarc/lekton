//! A place in a text.

use core::ops::Range;
use lekton_scan::find_line_break;

/// A text and how much of it is read.
#[derive(Clone, Copy)]
pub(crate) struct Cursor<'a> {
    /// The text up to where the reading ends.
    text: &'a str,
    /// The end of `text` that is not read yet.
    rest: &'a str,
}

impl<'a> Cursor<'a> {
    /// The start of a text.
    pub(crate) const fn new(text: &'a str) -> Cursor<'a> {
        Cursor { text, rest: text }
    }

    /// The text up to where the reading ends.
    pub(crate) const fn text(&self) -> &'a str {
        self.text
    }

    /// What is not read yet.
    pub(crate) const fn rest(&self) -> &'a str {
        self.rest
    }

    /// The number of bytes that are read.
    pub(crate) const fn position(&self) -> usize {
        self.text.len() - self.rest.len()
    }

    /// The bytes from `start` to here.
    pub(crate) const fn since(&self, start: usize) -> Range<usize> {
        start..self.position()
    }

    /// The next byte, or `None` at the end of the text.
    pub(crate) const fn peek(&self) -> Option<u8> {
        self.rest.as_bytes().first().copied()
    }

    /// Reads the next `length` bytes, or gives `None` and stays if a character or the text does not end there.
    pub(crate) fn take(&mut self, length: usize) -> Option<&'a str> {
        let (taken, rest) = self.rest.split_at_checked(length)?;
        self.rest = rest;
        Some(taken)
    }

    /// Reads `expected` if it comes next, and says whether it did.
    pub(crate) fn pass(&mut self, expected: char) -> bool {
        match self.rest.strip_prefix(expected) {
            Some(rest) => {
                self.rest = rest;
                true
            }
            None => false,
        }
    }

    /// Reads `expected` if it comes next, and says whether it did.
    pub(crate) fn pass_text(&mut self, expected: &str) -> bool {
        match self.rest.strip_prefix(expected) {
            Some(rest) => {
                self.rest = rest;
                true
            }
            None => false,
        }
    }

    /// Reads the spaces and tabs that come next, the white space of section 4 of N-Quads.
    pub(crate) fn skip_blanks(&mut self) {
        while let Some(rest) = self.rest.strip_prefix([' ', '\t']) {
            self.rest = rest;
        }
    }

    /// Reads everything up to the end of the line, without the line break. It gives `None` and stays if a character does not end
    /// there, which a line break rules out.
    fn take_line(&mut self) -> Option<&'a str> {
        let end = find_line_break(self.rest.as_bytes());
        self.take(end.unwrap_or(self.rest.len()))
    }

    /// Reads line breaks, blank lines and comments up to the next statement, and says whether there is one. A comment that cannot
    /// be read counts as a statement, so it is reported and not passed over.
    pub(crate) fn skip_to_statement(&mut self) -> bool {
        loop {
            self.skip_blanks();
            if let Some(rest) = self.rest.strip_prefix(['\n', '\r']) {
                self.rest = rest;
            } else if self.peek() != Some(b'#') || self.take_line().is_none() {
                return !self.rest.is_empty();
            }
        }
    }

    /// Gives up the rest of the text.
    pub(crate) const fn finish(&mut self) {
        self.rest = "";
    }
}

#[cfg(test)]
mod tests;
