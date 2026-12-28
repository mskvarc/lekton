//! The same statements in other spellings that the grammars allow.

use crate::grammar::{Object, Statement};
use std::fmt::Write;

/// A way to write statements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Nothing between two terms where nothing has to be, and a line feed after each statement but the last.
    Dense,
    /// White space wherever it can stand, comments, empty lines and the line ends of Windows.
    Spacious,
    /// Every character of an IRI and a literal as `\U` with eight digits, and carriage returns as line ends.
    Escaped,
}

impl Style {
    /// Every style.
    pub const ALL: [Style; 3] = [Style::Dense, Style::Spacious, Style::Escaped];

    /// The text of the statements, or `None` if an escape in one of them names no character.
    #[must_use]
    pub fn write(self, statements: &[Statement]) -> Option<String> {
        let lines = statements.iter().map(|statement| {
            let Statement::Terms(terms) = statement else {
                return None;
            };
            Some(self.line(terms))
        });
        let lines = lines.collect::<Option<Vec<String>>>()?;
        Some(match self {
            Style::Dense => lines.join("\n"),
            Style::Spacious => format!("# <a> \"b\n\r\n{}\t", lines.join(" \t# _:c .\r\n\r\n \r\n")),
            Style::Escaped => format!("{}\r", lines.join("\r")),
        })
    }

    /// The statement of these terms, with its dot.
    fn line(self, terms: &[Object]) -> String {
        let gap = match self {
            Style::Dense | Style::Escaped => "",
            Style::Spacious => " \t",
        };
        let mut line = gap.to_owned();
        for term in terms {
            // The label of a blank node goes on until something ends it, and so does a language tag.
            let is_open = line.ends_with(|last: char| !matches!(last, '>' | '"' | ' ' | '\t'));
            if is_open && !line.is_empty() && matches!(term, Object::Blank(_)) {
                line.push(' ');
            }
            line.push_str(&self.term(term, gap));
            line.push_str(gap);
        }
        line.push('.');
        line
    }

    /// A term.
    fn term(self, term: &Object, gap: &str) -> String {
        match term {
            Object::Iri(iri) => format!("<{}>", self.characters(iri)),
            Object::Blank(label) => format!("_:{label}"),
            Object::Literal { lexical, datatype, tag } => {
                let lexical = self.characters(lexical);
                match (datatype, tag) {
                    (Some(datatype), _) => format!("\"{lexical}\"{gap}^^{gap}<{}>", self.characters(datatype)),
                    (None, Some(tag)) => format!("\"{lexical}\"{gap}@{tag}"),
                    (None, None) => format!("\"{lexical}\""),
                }
            }
        }
    }

    /// The characters between the delimiters of an IRI or a literal.
    fn characters(self, text: &str) -> String {
        let mut written = String::new();
        for character in text.chars() {
            let needs_escape = matches!(character, '"' | '\\' | '\n' | '\r' | '<' | '>');
            if self == Style::Escaped || needs_escape {
                // Writing into a string does not fail.
                let _ = write!(written, "\\U{:08X}", u32::from(character));
            } else {
                written.push(character);
            }
        }
        written
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        grammar::{Format, Grammar},
        respelling::Style,
    };

    #[test]
    fn each_style_gives_the_same_statements() {
        let grammar = Grammar::read(Format::NQuads).unwrap();
        let text = "_:a <b:c> _:d _:e .\n<b:c> <b:c> \"x\\n\\\"\"^^<b:d> .\n_:a <b:c> \"\u{E9}\"@en-GB _:e .\n";
        let statements = grammar.statements(text).unwrap();
        let written = Style::ALL.map(|style| style.write(&statements).unwrap());
        assert!(written[0].starts_with("_:a<b:c>_:d _:e.\n<b:c><b:c>\"x"), "{}", written[0]);
        assert!(written[1].contains(" \t_:a \t<b:c> \t_:d \t_:e \t. \t# _:c .\r\n\r\n"), "{}", written[1]);
        assert!(written[2].contains("<\\U00000062\\U0000003A\\U00000063>"), "{}", written[2]);
        for text in written {
            assert_eq!(grammar.statements(&text), Ok(statements.clone()), "{text}");
        }
    }
}
