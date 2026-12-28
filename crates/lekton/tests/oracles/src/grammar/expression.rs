//! The rules of a grammar, and what they derive.

use std::{
    collections::{BTreeMap, BTreeSet},
    ops::RangeInclusive,
};

/// The right side of a rule, or a part of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Expression {
    /// A quoted text.
    Text(String),
    /// One character that is in one of the ranges, or in none of them if `is_negated`.
    Character {
        /// The ranges.
        ranges: Vec<RangeInclusive<char>>,
        /// Whether the ranges hold the characters that are not meant.
        is_negated: bool,
    },
    /// The name of a rule.
    Rule(String),
    /// Parts that follow each other.
    Sequence(Vec<Expression>),
    /// Parts of which one is there.
    Choice(Vec<Expression>),
    /// A part that is repeated.
    Repeat {
        /// The part.
        part: Box<Expression>,
        /// Whether it can be missing.
        can_be_missing: bool,
        /// Whether it can be there more than once.
        can_be_many: bool,
    },
}

/// The rules of a grammar by name.
#[derive(Debug, Clone, Default)]
pub(super) struct Rules(BTreeMap<String, Expression>);

/// Whether a rule describes a terminal, whose name is in upper case in both standards.
fn is_terminal(name: &str) -> bool {
    !name.contains(|character: char| character.is_ascii_lowercase())
}

impl Rules {
    /// Adds a rule, which takes the place of one with the same name.
    pub(super) fn insert(&mut self, name: String, expression: Expression) {
        self.0.insert(name, expression);
    }

    /// Whether every rule that is named is there.
    pub(super) fn is_closed(&self) -> bool {
        let mut parts: Vec<&Expression> = self.0.values().collect();
        while let Some(part) = parts.pop() {
            match part {
                Expression::Rule(name) if !self.0.contains_key(name) => return false,
                Expression::Rule(_) | Expression::Text(_) | Expression::Character { .. } => {}
                Expression::Sequence(inner) | Expression::Choice(inner) => parts.extend(inner),
                Expression::Repeat { part, .. } => parts.push(part),
            }
        }
        true
    }

    /// The ranges of characters of every rule.
    pub(super) fn ranges(&self) -> impl Iterator<Item = &RangeInclusive<char>> {
        let mut parts: Vec<&Expression> = self.0.values().collect();
        let mut found = Vec::new();
        while let Some(part) = parts.pop() {
            match part {
                Expression::Character { ranges, .. } => found.extend(ranges),
                Expression::Rule(_) | Expression::Text(_) => {}
                Expression::Sequence(inner) | Expression::Choice(inner) => parts.extend(inner),
                Expression::Repeat { part, .. } => parts.push(part),
            }
        }
        found.into_iter()
    }

    /// The name and the length of the longest terminal at the start of a text, of those that the rule `start` can lead to. A
    /// quoted text in a rule that is no terminal is a terminal under its own name.
    pub(super) fn longest_terminal<'a>(&'a self, start: &str, text: &str) -> Option<(&'a str, usize)> {
        self.terminals(start)
            .into_iter()
            .filter_map(|(name, expression)| Some((name, self.ends(expression, text, 0).last().copied()?)))
            .max_by_key(|(_, length)| *length)
            .filter(|(_, length)| *length > 0)
    }

    /// Whether the rule `start` derives these terminals.
    pub(super) fn derives(&self, start: &str, terminals: &[&str]) -> bool {
        self.0
            .get(start)
            .is_some_and(|rule| self.phrase_ends(rule, terminals, 0).contains(&terminals.len()))
    }

    /// The terminals that a rule can lead to.
    fn terminals(&self, start: &str) -> BTreeMap<&str, &Expression> {
        let mut found = BTreeMap::new();
        let mut seen = BTreeSet::new();
        let mut parts: Vec<&Expression> = self.0.get(start).into_iter().collect();
        while let Some(part) = parts.pop() {
            match part {
                Expression::Text(text) => {
                    found.insert(text.as_str(), part);
                }
                Expression::Rule(name) => match self.0.get(name) {
                    Some(rule) if is_terminal(name) => {
                        found.insert(name.as_str(), rule);
                    }
                    Some(rule) if seen.insert(name) => parts.push(rule),
                    Some(_) | None => {}
                },
                Expression::Character { .. } => {}
                Expression::Sequence(inner) | Expression::Choice(inner) => parts.extend(inner),
                Expression::Repeat { part, .. } => parts.push(part),
            }
        }
        found
    }

    /// Every place where a match that begins at `start` can end, in a text.
    fn ends(&self, expression: &Expression, text: &str, start: usize) -> BTreeSet<usize> {
        match expression {
            Expression::Text(expected) => {
                let rest = text.get(start..).unwrap_or_default();
                rest.starts_with(expected.as_str()).then_some(start + expected.len()).into_iter().collect()
            }
            Expression::Character { ranges, is_negated } => {
                let next = text.get(start..).and_then(|rest| rest.chars().next());
                next.filter(|next| ranges.iter().any(|range| range.contains(next)) != *is_negated)
                    .map(|next| start + next.len_utf8())
                    .into_iter()
                    .collect()
            }
            Expression::Rule(name) => self.0.get(name).map(|rule| self.ends(rule, text, start)).unwrap_or_default(),
            Expression::Sequence(_) | Expression::Choice(_) | Expression::Repeat { .. } => {
                combine(expression, start, |part, place| self.ends(part, text, place))
            }
        }
    }

    /// Every place where a match that begins at `start` can end, in a list of terminals.
    fn phrase_ends(&self, expression: &Expression, terminals: &[&str], start: usize) -> BTreeSet<usize> {
        let is_next = |name: &str| terminals.get(start).is_some_and(|next| *next == name);
        match expression {
            Expression::Text(name) => is_next(name).then_some(start + 1).into_iter().collect(),
            Expression::Rule(name) if is_terminal(name) => is_next(name).then_some(start + 1).into_iter().collect(),
            Expression::Rule(name) => self.0.get(name).map(|rule| self.phrase_ends(rule, terminals, start)).unwrap_or_default(),
            Expression::Character { .. } => BTreeSet::new(),
            Expression::Sequence(_) | Expression::Choice(_) | Expression::Repeat { .. } => {
                combine(expression, start, |part, place| self.phrase_ends(part, terminals, place))
            }
        }
    }
}

/// The ends of an expression that is made of others, whose ends `ends` gives.
fn combine(expression: &Expression, start: usize, ends: impl Fn(&Expression, usize) -> BTreeSet<usize>) -> BTreeSet<usize> {
    let after = |part: &Expression, places: &BTreeSet<usize>| -> BTreeSet<usize> { places.iter().flat_map(|place| ends(part, *place)).collect() };
    match expression {
        Expression::Text(_) | Expression::Character { .. } | Expression::Rule(_) => BTreeSet::new(),
        Expression::Sequence(parts) => parts.iter().fold(BTreeSet::from([start]), |places, part| after(part, &places)),
        Expression::Choice(parts) => parts.iter().flat_map(|part| ends(part, start)).collect(),
        Expression::Repeat {
            part,
            can_be_missing,
            can_be_many,
        } => {
            let mut last = ends(part, start);
            let mut found = last.clone();
            while *can_be_many && !last.is_empty() {
                last = after(part, &last).difference(&found).copied().collect();
                found.extend(&last);
            }
            if *can_be_missing {
                found.insert(start);
            }
            found
        }
    }
}
