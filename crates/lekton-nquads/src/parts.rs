//! Reading a large text with several threads.
//!
//! No token holds a line break, so a text can be cut behind any of them. Each part is read with a dictionary and a scope of
//! its own, which are then joined in the order of the text. The ids are therefore those that one thread would give.

#[cfg(any(test, lekton_fuzzing))]
pub(crate) mod comparison;
mod first_mistake;

use crate::{Options, ParseError, Statements, Syntax, cursor::Cursor, parts::first_mistake::FirstMistake};
use alloc::vec::Vec;
use lekton_rdf::{BlankScope, Dictionary, Quad};
use lekton_scan::find_line_break;
use std::thread::{Builder, scope};

/// The least number of bytes that are worth a thread.
const PART_LENGTH: usize = 4 << 20;

/// The least number of bytes that are read in parts.
const TEXT_LENGTH: usize = 16 << 20;

/// The most parts of a text. Joining them takes one thread, so more parts gain little.
const MOST_PARTS: usize = 8;

/// The number of parts in which a text of `length` bytes is read, each with a thread, if there can be `threads` of them.
pub(crate) fn part_count(length: usize, threads: usize) -> usize {
    if length < TEXT_LENGTH {
        return 1;
    }
    threads.clamp(1, MOST_PARTS).min(length / PART_LENGTH)
}

/// Reads a text in at most `count` parts, and gives what [`Statements`] gives for the whole.
///
/// The dictionary gets the terms that one thread would add, unless it becomes full. It can then have terms from behind the
/// place where it did.
pub(crate) fn read_parts(text: &str, syntax: Syntax, count: usize, dictionary: &mut Dictionary, labels: &mut BlankScope) -> Result<Vec<Quad>, ParseError> {
    let read = |text: &str, number, mistake: &FirstMistake| ReadPart::new(text, syntax, number, mistake);
    join_parts(text, syntax, count, dictionary, labels, read)
}

/// Cuts a text into at most `count` parts and joins what comes of them. The first is read here, and `read` reads each other
/// one on a thread of its own, given its text, its number and what is known about mistakes.
fn join_parts<'a>(
    text: &'a str,
    syntax: Syntax,
    count: usize,
    dictionary: &mut Dictionary,
    labels: &mut BlankScope,
    read: impl Fn(&'a str, usize, &FirstMistake) -> Option<ReadPart> + Sync,
) -> Result<Vec<Quad>, ParseError> {
    let mut parts = split(text, count).unwrap_or_default().into_iter();
    let first = parts.next().unwrap_or(Cursor::new(text));
    let (read, mistake) = (&read, &FirstMistake::new());
    scope(|scope| {
        let spawn = |(number, part): (usize, Cursor<'a>)| {
            let text = part.rest();
            let reader = Builder::new().spawn_scoped(scope, move || read(text, number, mistake));
            (number, part, reader)
        };
        let others: Vec<_> = (1..).zip(parts).map(spawn).collect();
        #[cfg(test)]
        tests::THREADS.set(1 + others.iter().filter(|(_, _, reader)| reader.is_ok()).count());
        let mut quads = Statements::read_all(first, syntax, dictionary, labels).inspect_err(|_| mistake.found_in(0));
        for (number, part, reader) in others {
            // Every thread is joined, also behind a mistake, because the scope panics for one that panicked and was not.
            let read = reader.ok().and_then(|reader| reader.join().ok()).flatten();
            let Ok(before) = &mut quads else { continue };
            // A part without a result has a mistake, or no thread could read it. Reading it here finds the place of the
            // mistake.
            let more = match read.and_then(|read| read.join(dictionary, labels)) {
                Some(more) => Ok(more),
                None => Statements::read_all(part, syntax, dictionary, labels),
            };
            match more {
                Ok(more) => before.extend(more),
                Err(error) => {
                    mistake.found_in(number);
                    quads = Err(error);
                }
            }
        }
        quads
    })
}

/// Cuts a text behind line breaks into at most `count` parts of similar length, longer where a line is. Each ends where the
/// next begins, and its positions are those of the whole text. `None` stands for a cut within a character, which a line
/// break rules out.
fn split(text: &str, count: usize) -> Option<Vec<Cursor<'_>>> {
    let mut parts = Vec::new();
    let mut start = 0;
    for number in 1..count {
        // Dividing first keeps the product below the length.
        let earliest = text.len() / count * number;
        if earliest <= start {
            // A long line already took this part.
            continue;
        }
        let Some(length) = text.as_bytes().get(earliest..).and_then(find_line_break) else {
            break;
        };
        let end = earliest + length + 1;
        parts.push(part(text, start, end)?);
        start = end;
    }
    parts.push(part(text, start, text.len())?);
    Some(parts)
}

/// The part of a text that begins at `start` and ends at `end`, or `None` if a character crosses one of them.
fn part(text: &str, start: usize, end: usize) -> Option<Cursor<'_>> {
    let mut cursor = Cursor::new(text.get(..end)?);
    cursor.take(start).map(|_| cursor)
}

/// A part of a text that was read on its own.
struct ReadPart {
    /// The terms of the part.
    dictionary: Dictionary,
    /// The labels of its blank nodes.
    labels: BlankScope,
    /// Its statements, with the ids of its own dictionary.
    quads: Vec<Quad>,
}

impl ReadPart {
    /// Reads the part with this number. It gives `None` if the part has a mistake, which it then records, and as soon as
    /// there is a mistake in a part before.
    fn new(text: &str, syntax: Syntax, number: usize, mistake: &FirstMistake) -> Option<ReadPart> {
        let (mut dictionary, mut labels, mut quads) = (Dictionary::new(), BlankScope::new(), Vec::new());
        for statement in Options::new().syntax(syntax).statements_in(text, &mut dictionary, &mut labels) {
            if mistake.is_before(number) {
                return None;
            }
            quads.push(statement.inspect_err(|_| mistake.found_in(number)).ok()?.quad());
        }
        Some(ReadPart { dictionary, labels, quads })
    }

    /// Moves the terms into the dictionary of the text and gives the statements with its ids, or `None` if it is full.
    fn join(self, dictionary: &mut Dictionary, labels: &mut BlankScope) -> Option<Vec<Quad>> {
        let ids = dictionary.merge_part(labels, &self.dictionary, &self.labels).ok()?;
        self.quads.into_iter().map(|quad| ids.quad(quad)).collect()
    }
}

#[cfg(test)]
mod tests;
