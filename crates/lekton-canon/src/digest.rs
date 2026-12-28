//! Running a hash function, and its output with the hexadecimal digits.

use crate::HashAlgorithm;
use alloc::vec::Vec;
use core::{fmt, str};
use sha2::{Digest as _, Sha256, Sha384, Sha512};

/// What a hash function gives. Outputs of the same function are in the order of their hexadecimal digits.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Digest {
    /// The output of SHA-256.
    Sha256([u8; 32]),
    /// The output of SHA-384.
    Sha384([u8; 48]),
    /// The output of SHA-512.
    Sha512([u8; 64]),
}

impl Digest {
    /// The bytes.
    pub(crate) const fn as_bytes(&self) -> &[u8] {
        match self {
            Digest::Sha256(bytes) => bytes,
            Digest::Sha384(bytes) => bytes,
            Digest::Sha512(bytes) => bytes,
        }
    }

    /// The lowercase hexadecimal digits.
    fn digits(&self) -> Digits {
        match self {
            Digest::Sha256(bytes) => Digits::Sha256(bytes.map(pair)),
            Digest::Sha384(bytes) => Digits::Sha384(bytes.map(pair)),
            Digest::Sha512(bytes) => Digits::Sha512(bytes.map(pair)),
        }
    }

    /// Adds the lowercase hexadecimal digits to a text.
    pub(crate) fn write_digits(&self, text: &mut Vec<u8>) {
        text.extend_from_slice(self.digits().as_bytes());
    }

    /// Whether these are the hexadecimal digits, in lowercase or uppercase.
    pub(crate) fn has_digits(&self, digits: &[u8]) -> bool {
        self.digits().as_bytes().eq_ignore_ascii_case(digits)
    }

    /// The function that gave it.
    pub(crate) const fn algorithm(&self) -> HashAlgorithm {
        match self {
            Digest::Sha256(_) => HashAlgorithm::Sha256,
            Digest::Sha384(_) => HashAlgorithm::Sha384,
            Digest::Sha512(_) => HashAlgorithm::Sha512,
        }
    }
}

/// The hexadecimal digits of a hash, two for each byte.
enum Digits {
    /// Those of an output of SHA-256.
    Sha256([[u8; 2]; 32]),
    /// Those of an output of SHA-384.
    Sha384([[u8; 2]; 48]),
    /// Those of an output of SHA-512.
    Sha512([[u8; 2]; 64]),
}

impl Digits {
    /// The digits, which are ASCII.
    const fn as_bytes(&self) -> &[u8] {
        match self {
            Digits::Sha256(pairs) => pairs.as_flattened(),
            Digits::Sha384(pairs) => pairs.as_flattened(),
            Digits::Sha512(pairs) => pairs.as_flattened(),
        }
    }

    /// The digits as text. They are ASCII, so there always is one.
    fn as_str(&self) -> Result<&str, fmt::Error> {
        str::from_utf8(self.as_bytes()).map_err(|_| fmt::Error)
    }
}

/// Lowercase hexadecimal digits.
impl fmt::Display for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.digits().as_str()?, f)
    }
}

/// The digits as those of one number.
impl fmt::LowerHex for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad_integral(true, "0x", self.digits().as_str()?)
    }
}

/// The digits as well, because a list of numbers is hard to compare with anything.
impl fmt::Debug for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// The two hexadecimal digits of a byte.
const fn pair(byte: u8) -> [u8; 2] {
    [digit(byte >> 4), digit(byte & 0xF)]
}

/// The hexadecimal digit of a number below 16.
const fn digit(value: u8) -> u8 {
    match value {
        0..=9 => b'0' + value,
        letter => b'a' + (letter - 10),
    }
}

/// A hash function that takes its input in pieces.
#[derive(Clone, Debug)]
pub(crate) enum Hasher {
    /// SHA-256.
    Sha256(Sha256),
    /// SHA-384.
    Sha384(Sha384),
    /// SHA-512.
    Sha512(Sha512),
}

impl Hasher {
    /// The hash function before any input.
    pub(crate) fn new(algorithm: HashAlgorithm) -> Hasher {
        match algorithm {
            HashAlgorithm::Sha256 => Hasher::Sha256(Sha256::new()),
            HashAlgorithm::Sha384 => Hasher::Sha384(Sha384::new()),
            HashAlgorithm::Sha512 => Hasher::Sha512(Sha512::new()),
        }
    }

    /// Adds a piece of the input.
    pub(crate) fn update(&mut self, text: impl AsRef<[u8]>) {
        match self {
            Hasher::Sha256(hasher) => hasher.update(text),
            Hasher::Sha384(hasher) => hasher.update(text),
            Hasher::Sha512(hasher) => hasher.update(text),
        }
    }

    /// The hash of the input.
    pub(crate) fn finish(self) -> Digest {
        match self {
            Hasher::Sha256(hasher) => Digest::Sha256(hasher.finalize().into()),
            Hasher::Sha384(hasher) => Digest::Sha384(hasher.finalize().into()),
            Hasher::Sha512(hasher) => Digest::Sha512(hasher.finalize().into()),
        }
    }
}

/// Adds what is written to the input.
impl fmt::Write for Hasher {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.update(text);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
