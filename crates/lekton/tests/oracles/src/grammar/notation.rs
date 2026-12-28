//! The notation of XML 1.0 section 6, in which the standards write their grammars.

use crate::grammar::expression::{Expression, Rules};
use std::{iter, ops::RangeInclusive};

/// Reads rules, one per line, each as a number in brackets, a name, `::=` and an expression.
pub(super) fn read(text: &str) -> Option<Rules> {
    let mut rules = Rules::default();
    for line in text.lines() {
        let (head, body) = line.split_once(" ::= ")?;
        let (_, name) = head.split_once("] ")?;
        let mut rest = body;
        let expression = choice(&mut rest)?;
        if !rest.is_empty() {
            return None;
        }
        rules.insert(name.to_owned(), expression);
    }
    rules.is_closed().then_some(rules)
}

/// Takes `prefix` from the start of the rest, if it is there.
fn take(rest: &mut &str, prefix: &str) -> bool {
    let after = rest.strip_prefix(prefix);
    *rest = after.unwrap_or(rest);
    after.is_some()
}

/// Parts between `|`.
fn choice(rest: &mut &str) -> Option<Expression> {
    let mut parts = vec![sequence(rest)?];
    while take(rest, "|") {
        parts.push(sequence(rest)?);
    }
    single(parts).or_else(Expression::Choice)
}

/// Parts that follow each other.
fn sequence(rest: &mut &str) -> Option<Expression> {
    let mut parts = Vec::new();
    loop {
        *rest = rest.trim_start_matches(' ');
        if rest.is_empty() || rest.starts_with(['|', ')']) {
            return single(parts).or_else(Expression::Sequence);
        }
        parts.push(repeated(rest)?);
    }
}

/// The only one of some parts, or all of them if they are several.
fn single(mut parts: Vec<Expression>) -> Parts {
    match parts.pop() {
        Some(part) if parts.is_empty() => Parts::One(part),
        Some(last) => {
            parts.push(last);
            Parts::Several(parts)
        }
        None => Parts::None,
    }
}

/// How many parts there are.
enum Parts {
    /// None, which no rule has.
    None,
    /// One.
    One(Expression),
    /// More than one.
    Several(Vec<Expression>),
}

impl Parts {
    /// The one part, or what `join` makes of several.
    fn or_else(self, join: impl FnOnce(Vec<Expression>) -> Expression) -> Option<Expression> {
        match self {
            Parts::None => None,
            Parts::One(part) => Some(part),
            Parts::Several(parts) => Some(join(parts)),
        }
    }
}

/// A part and the `?`, `*` or `+` after it.
fn repeated(rest: &mut &str) -> Option<Expression> {
    let part = part(rest)?;
    let (can_be_missing, can_be_many) = match rest.chars().next() {
        Some('?') => (true, false),
        Some('*') => (true, true),
        Some('+') => (false, true),
        Some(_) | None => return Some(part),
    };
    *rest = rest.get(1..)?;
    Some(Expression::Repeat {
        part: Box::new(part),
        can_be_missing,
        can_be_many,
    })
}

/// A quoted text, a set of characters, one character by its number, a group or the name of a rule.
fn part(rest: &mut &str) -> Option<Expression> {
    if take(rest, "'") {
        let (text, after) = rest.split_once('\'')?;
        *rest = after;
        return Some(Expression::Text(text.to_owned()));
    }
    if take(rest, "(") {
        let inner = choice(rest)?;
        return take(rest, ")").then_some(inner);
    }
    if take(rest, "[") {
        let is_negated = take(rest, "^");
        let mut ranges = Vec::new();
        while !take(rest, "]") {
            ranges.push(range(rest)?);
        }
        return Some(Expression::Character { ranges, is_negated });
    }
    if rest.starts_with("#x") {
        let character = character(rest)?;
        return Some(Expression::Character {
            ranges: iter::once(character..=character).collect(),
            is_negated: false,
        });
    }
    let length = rest.find(|next: char| !next.is_ascii_alphanumeric() && next != '_').unwrap_or(rest.len());
    let (name, after) = rest.split_at_checked(length)?;
    *rest = after;
    (!name.is_empty()).then(|| Expression::Rule(name.to_owned()))
}

/// One character of a set, or two with a `-` between them.
fn range(rest: &mut &str) -> Option<RangeInclusive<char>> {
    let first = character(rest)?;
    let last = if take(rest, "-") { character(rest)? } else { first };
    Some(first..=last)
}

/// A character, as itself or as `#x` and its number in hexadecimal digits.
fn character(rest: &mut &str) -> Option<char> {
    if take(rest, "#x") {
        let length = rest.find(|next: char| !next.is_ascii_hexdigit()).unwrap_or(rest.len());
        let (digits, after) = rest.split_at_checked(length)?;
        *rest = after;
        return char::from_u32(u32::from_str_radix(digits, 16).ok()?);
    }
    let mut characters = rest.chars();
    let first = characters.next()?;
    *rest = characters.as_str();
    Some(first)
}
