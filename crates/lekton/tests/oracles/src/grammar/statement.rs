//! The terms of a statement, made from its terminals as the section on parsing of each standard says.

/// A terminal of a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Token<'a> {
    /// The name of its rule, or its text if it has none.
    pub(super) name: &'a str,
    /// Its text.
    pub(super) text: &'a str,
}

/// A subject, a predicate, an object or a graph name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Object {
    /// An IRI.
    Iri(String),
    /// A blank node with its label.
    Blank(String),
    /// A literal.
    Literal {
        /// The lexical form.
        lexical: String,
        /// The IRI of the datatype, if one is written.
        datatype: Option<String>,
        /// The language tag, if there is one.
        tag: Option<String>,
    },
}

/// A statement of a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    /// The subject, the predicate, the object and, in a named graph, its name.
    Terms(Vec<Object>),
    /// A numeric escape in it names no character. The grammar has only digits there.
    NoCharacter,
}

impl Statement {
    /// The statement of the terminals of one line, or `None` if there are none.
    pub(super) fn of_tokens(tokens: &[Token<'_>]) -> Option<Statement> {
        if tokens.is_empty() {
            return None;
        }
        Some(terms(tokens).map_or(Statement::NoCharacter, Statement::Terms))
    }
}

/// The terms of a line.
fn terms(tokens: &[Token<'_>]) -> Option<Vec<Object>> {
    let mut terms: Vec<Object> = Vec::new();
    let mut is_datatype = false;
    for token in tokens {
        let inside = |before: usize, after: usize| token.text.len().checked_sub(after).and_then(|end| token.text.get(before..end));
        match token.name {
            "IRIREF" => {
                let iri = unescape(inside(1, 1)?)?;
                match terms.last_mut() {
                    Some(Object::Literal { datatype, .. }) if is_datatype => *datatype = Some(iri),
                    Some(_) | None => terms.push(Object::Iri(iri)),
                }
            }
            "BLANK_NODE_LABEL" => terms.push(Object::Blank(inside(2, 0)?.to_owned())),
            "STRING_LITERAL_QUOTE" => terms.push(Object::Literal {
                lexical: unescape(inside(1, 1)?)?,
                datatype: None,
                tag: None,
            }),
            "LANGTAG" => {
                if let Some(Object::Literal { tag, .. }) = terms.last_mut() {
                    *tag = Some(inside(1, 0)?.to_owned());
                }
            }
            // The dot and `^^`, after which only an IRI can stand.
            _ => {}
        }
        is_datatype = token.name == "^^";
    }
    Some(terms)
}

/// The text with a character in place of each escape sequence, or `None` if one names no character.
fn unescape(text: &str) -> Option<String> {
    let mut plain = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('\\') {
        plain.push_str(before);
        let kind = after.chars().next()?;
        let digits = match kind {
            'u' => 4,
            'U' => 8,
            _ => 0,
        };
        plain.push(match kind {
            't' => '\t',
            'b' => '\u{8}',
            'n' => '\n',
            'r' => '\r',
            'f' => '\u{C}',
            'u' | 'U' => char::from_u32(u32::from_str_radix(after.get(1..=digits)?, 16).ok()?)?,
            other => other,
        });
        rest = after.get(1 + digits..)?;
    }
    plain.push_str(rest);
    Some(plain)
}
