//! The identifiers that the algorithm issues.

use crate::digest::Digest;
use alloc::vec::Vec;
use core::{cmp::Ordering, fmt};

/// An identifier that was issued for a blank node.
///
/// Identifiers are in the order of their texts where another identifier follows each, as in a path of the Hash N-Degree
/// Quads algorithm. There `b10` comes before `b1`, because the `_` that follows `b1` is greater than every digit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Identifier {
    /// One of the temporary identifiers `b0`, `b1` and so on (section 4.4.3, step 5.2.2).
    Temporary(usize),
    /// One of the canonical identifiers `c14n0`, `c14n1` and so on (section 4.2).
    Canonical(usize),
}

impl Identifier {
    /// The bytes that the text of an identifier has at most, as long as there are fewer than ten thousand million nodes.
    pub(super) const MOST_BYTES: usize = 16;

    /// Adds the text that [`Display`](fmt::Display) gives to another one.
    pub(super) fn write(self, text: &mut Vec<u8>) {
        let (start, mut number) = match self {
            Identifier::Temporary(number) => ("_:b", number),
            Identifier::Canonical(number) => ("_:c14n", number),
        };
        text.extend_from_slice(start.as_bytes());
        let first_digit = text.len();
        loop {
            text.extend(u8::try_from(number % 10).map(|digit| b'0' + digit));
            number /= 10;
            if number == 0 {
                break;
            }
        }
        if let Some(digits) = text.get_mut(first_digit..) {
            digits.reverse();
        }
    }

    /// Adds the identifier and the hash of its node to a path (section 4.8.3, steps 5.4.5.2 and 5.4.5.3).
    pub(super) fn write_with_hash(self, digest: Digest, path: &mut Vec<u8>) {
        self.write(path);
        path.push(b'<');
        digest.write_digits(path);
        path.push(b'>');
    }
}

/// The identifier with the `_:` of a blank node.
impl fmt::Display for Identifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Identifier::Temporary(number) => write!(f, "_:b{number}"),
            Identifier::Canonical(number) => write!(f, "_:c14n{number}"),
        }
    }
}

// A derive would compare the numbers and not the texts.
impl Ord for Identifier {
    fn cmp(&self, other: &Identifier) -> Ordering {
        match (*self, *other) {
            (Identifier::Temporary(one), Identifier::Temporary(two)) | (Identifier::Canonical(one), Identifier::Canonical(two)) => compare_digits(one, two),
            (Identifier::Temporary(_), Identifier::Canonical(_)) => Ordering::Less,
            (Identifier::Canonical(_), Identifier::Temporary(_)) => Ordering::Greater,
        }
    }
}

impl PartialOrd for Identifier {
    fn partial_cmp(&self, other: &Identifier) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Compares the decimal digits of two numbers from the left. A number whose digits begin those of the other is the greater
/// one.
fn compare_digits(one: usize, two: usize) -> Ordering {
    /// The number of digits after the first one.
    const fn scale(number: usize) -> u32 {
        match number.checked_ilog10() {
            Some(scale) => scale,
            None => 0,
        }
    }
    /// The number without its last digits.
    const fn shorten(number: usize, digits: u32) -> usize {
        number / 10_usize.pow(digits)
    }
    match (scale(one), scale(two)) {
        (short, long) if short < long => one.cmp(&shorten(two, long - short)).then(Ordering::Greater),
        (long, short) if short < long => shorten(one, long - short).cmp(&two).then(Ordering::Less),
        _ => one.cmp(&two),
    }
}

#[cfg(test)]
mod tests;
