//! The choice of a hash function (RDFC-1.0 section 3.1).

/// The hash function of a canonicalization.
///
/// RDFC-1.0 section 3.1 names SHA-256 as the default, requires an implementation to support SHA-384 too and lets it offer
/// others. SHA-512 is such an addition. The enum is non-exhaustive, so that more can be added.
///
/// ```
/// use lekton_canon::HashAlgorithm;
///
/// assert_eq!(HashAlgorithm::default(), HashAlgorithm::Sha256);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
#[non_exhaustive]
pub enum HashAlgorithm {
    /// SHA-256, with 32 bytes.
    #[default]
    Sha256,
    /// SHA-384, with 48 bytes.
    Sha384,
    /// SHA-512, with 64 bytes.
    Sha512,
}
