//! The hash of a canonical form.

use crate::{HashAlgorithm, digest::Digest};
use core::fmt;

/// The hash of a canonical form.
///
/// It displays as lowercase hexadecimal digits, and [`as_bytes`](DatasetHash::as_bytes) gives the bytes. A stored hash is
/// compared with `==` if it is kept as bytes, and with [`matches_hex`](DatasetHash::matches_hex) if it is kept as text.
///
/// This crate gives isomorphic datasets the same hash under the same [`HashAlgorithm`] if the budget suffices for both, so it
/// serves as a key for finding duplicates. Another implementation can give another hash for a few datasets with named graphs, as
/// the [crate docs](crate#equal-datasets) explain.
///
/// Hashes of one [`HashAlgorithm`] are in the order of their digits, so they sort as their texts do. The order between hashes of
/// different functions is not specified.
///
/// ```
/// use std::collections::HashSet;
///
/// let mut seen = HashSet::new();
/// for text in [
///     "_:a <http://example.com/p> _:b .",
///     "_:x <http://example.com/p> _:y .",
/// ] {
///     let document = lekton_nquads::parse(text)?;
///     seen.insert(lekton_canon::canonicalize(&document)?.hash());
/// }
/// assert_eq!(seen.len(), 1);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DatasetHash {
    /// The output of the hash function, which knows the function.
    digest: Digest,
}

impl DatasetHash {
    /// The hash with this value.
    pub(crate) const fn new(digest: Digest) -> DatasetHash {
        DatasetHash { digest }
    }

    /// The bytes of the hash, as many as the [`HashAlgorithm`] gives.
    ///
    /// ```
    /// let canonical = lekton_canon::canonicalize(&lekton_rdf::Document::new())?;
    /// assert_eq!(canonical.hash().as_bytes().len(), 32);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8] {
        self.digest.as_bytes()
    }

    /// Whether a text has the hexadecimal digits of this hash, in lowercase or uppercase and with nothing around them.
    ///
    /// The text does not say which function it comes from, so a hash that was stored as text is only comparable if the
    /// [`HashAlgorithm`] is known.
    ///
    /// ```
    /// let hash = lekton_canon::canonicalize(&lekton_rdf::Document::new())?.hash();
    /// let stored = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    /// assert!(hash.matches_hex(stored));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn matches_hex(&self, digits: &str) -> bool {
        self.digest.has_digits(digits.as_bytes())
    }

    /// The function that was used.
    ///
    /// ```
    /// use lekton_canon::HashAlgorithm;
    ///
    /// let canonical = lekton_canon::canonicalize(&lekton_rdf::Document::new())?;
    /// assert_eq!(canonical.hash().algorithm(), HashAlgorithm::Sha256);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn algorithm(&self) -> HashAlgorithm {
        self.digest.algorithm()
    }
}

impl AsRef<[u8]> for DatasetHash {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

/// Compares the bytes.
///
/// ```
/// let hash = lekton_canon::canonicalize(&lekton_rdf::Document::new())?.hash();
/// let stored: Vec<u8> = hash.as_bytes().to_vec();
/// assert!(hash == *stored);
/// # Ok::<(), anyhow::Error>(())
/// ```
impl PartialEq<[u8]> for DatasetHash {
    fn eq(&self, bytes: &[u8]) -> bool {
        self.as_bytes() == bytes
    }
}

/// Compares the bytes.
impl PartialEq<&[u8]> for DatasetHash {
    fn eq(&self, bytes: &&[u8]) -> bool {
        self.as_bytes() == *bytes
    }
}

/// Compares the bytes. An array of another length than that of the hash is never equal.
///
/// ```
/// let hash = lekton_canon::canonicalize(&lekton_rdf::Document::new())?.hash();
/// let stored: [u8; 32] = hash.as_bytes().try_into()?;
/// assert!(hash == stored);
/// # Ok::<(), anyhow::Error>(())
/// ```
impl<const N: usize> PartialEq<[u8; N]> for DatasetHash {
    fn eq(&self, bytes: &[u8; N]) -> bool {
        self.as_bytes() == bytes
    }
}

/// Lowercase hexadecimal digits.
impl fmt::Display for DatasetHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.digest, f)
    }
}

/// The same digits as [`Display`](fmt::Display), with a leading `0x` for `{:#x}`.
impl fmt::LowerHex for DatasetHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::LowerHex::fmt(&self.digest, f)
    }
}

/// Shows the algorithm and the digits.
impl fmt::Debug for DatasetHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DatasetHash")
            .field("algorithm", &self.algorithm())
            .field("digest", &self.digest)
            .finish()
    }
}
