//! What the grammars of N-Quads and N-Triples say about a text, as the two standards print them.
//!
//! [`Grammar::read`] takes the rules from `tests/suites/grammar`, and [`Grammar::statements`] reads a text with them. It is slow, and
//! it shares no code with a parser. The grammars say nothing about what an IRI or a language tag has to look like, so they
//! accept texts that a parser refuses for that reason.

mod expression;
mod notation;
mod statement;

use crate::{
    grammar::{expression::Rules, statement::Token},
    suite,
};
use lekton_nquads::Syntax;
use std::{error::Error, fmt, fs, io};

pub use crate::grammar::statement::{Object, Statement};

/// A line format, with a grammar of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// RDF 1.1 N-Quads, whose grammar is in section 4.
    NQuads,
    /// RDF 1.1 N-Triples, whose grammar is in section 7.
    NTriples,
}

impl Format {
    /// Both formats.
    pub const ALL: [Format; 2] = [Format::NQuads, Format::NTriples];

    /// The syntax that `lekton-nquads` reads for it.
    #[must_use]
    pub const fn syntax(self) -> Syntax {
        match self {
            Format::NQuads => Syntax::NQuads,
            Format::NTriples => Syntax::NTriples,
        }
    }
}

/// Entry 30 of the errata of RDF 1.1, which takes the colon out of the labels of blank nodes.
const ERRATUM: &str = "[158s] PN_CHARS_U ::= PN_CHARS_BASE | '_'";

/// The grammar of a format.
#[derive(Debug, Clone)]
pub struct Grammar {
    /// The rules.
    rules: Rules,
    /// The name of the rule for a whole text.
    document: &'static str,
}

/// Why a text is not in the language of a grammar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// No terminal of the grammar begins at this byte.
    NoTerminal(usize),
    /// The terminals do not form a document.
    NoDocument,
}

impl Grammar {
    /// Reads the grammar of a format, with the erratum that changes it.
    ///
    /// # Errors
    ///
    /// The file of the grammar cannot be read or is not in the notation of XML 1.0 section 6.
    pub fn read(format: Format) -> io::Result<Grammar> {
        let (file, document) = match format {
            Format::NQuads => ("n-quads.ebnf", "nquadsDoc"),
            Format::NTriples => ("n-triples.ebnf", "ntriplesDoc"),
        };
        let text = fs::read_to_string(suite::root().join("grammar").join(file))?;
        let rules = notation::read(&format!("{text}{ERRATUM}\n")).ok_or_else(|| io::Error::other(format!("{file} is no grammar")))?;
        Ok(Grammar { rules, document })
    }

    /// The statements of a text, in its order.
    ///
    /// White space and comments can stand between any two terminals. A terminal is as long as it can be. Line ends with nothing
    /// but white space between them count as one, because a comment is white space and a line can hold nothing else.
    ///
    /// # Errors
    ///
    /// The grammar does not derive the text.
    pub fn statements(&self, text: &str) -> Result<Vec<Statement>, Refusal> {
        let tokens = self.tokens(text)?;
        let names: Vec<&str> = tokens.iter().map(|token| token.name).collect();
        if !self.rules.derives(self.document, &names) {
            return Err(Refusal::NoDocument);
        }
        Ok(tokens.split(|token| token.name == "EOL").filter_map(Statement::of_tokens).collect())
    }

    /// The first and the last character of every range that a terminal of the grammar names, and the characters beside them.
    #[must_use]
    pub fn boundaries(&self) -> Vec<char> {
        let mut characters: Vec<char> = self.rules.ranges().flat_map(|range| [*range.start(), *range.end()]).flat_map(beside).collect();
        characters.sort_unstable();
        characters.dedup();
        characters
    }

    /// The terminals of a text.
    fn tokens<'a>(&'a self, text: &'a str) -> Result<Vec<Token<'a>>, Refusal> {
        let mut tokens: Vec<Token<'a>> = Vec::new();
        let mut place = 0;
        loop {
            place += blank(text.get(place..).unwrap_or_default());
            let rest = text.get(place..).unwrap_or_default();
            if rest.is_empty() {
                return Ok(tokens);
            }
            let (name, length) = self.rules.longest_terminal(self.document, rest).ok_or(Refusal::NoTerminal(place))?;
            if name != "EOL" || tokens.last().is_none_or(|last| last.name != "EOL") {
                let text = rest.get(..length).unwrap_or_default();
                tokens.push(Token { name, text });
            }
            place += length;
        }
    }
}

/// The length of the white space and the comments at the start of a text.
fn blank(text: &str) -> usize {
    let mut length = 0;
    loop {
        let rest = text.get(length..).unwrap_or_default();
        let step = match rest.chars().next() {
            Some(' ' | '\t') => 1,
            Some('#') => rest.find(['\r', '\n']).unwrap_or(rest.len()),
            Some(_) | None => return length,
        };
        length += step;
    }
}

/// A character and the ones before and after it.
fn beside(character: char) -> impl Iterator<Item = char> {
    let number = u32::from(character);
    [number.checked_sub(1), Some(number), number.checked_add(1)]
        .into_iter()
        .flatten()
        .filter_map(char::from_u32)
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::NoTerminal(place) => write!(f, "no terminal begins at byte {place}"),
            Refusal::NoDocument => f.write_str("the terminals form no document"),
        }
    }
}

impl Error for Refusal {}

#[cfg(test)]
mod tests;
