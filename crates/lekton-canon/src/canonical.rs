//! The result of a canonicalization.

use crate::{DatasetHash, HashAlgorithm, Labels, digest::Hasher, labels::LabelTable};
use alloc::string::String;
use core::fmt;
use lekton_rdf::TermId;

/// The canonical form of a dataset.
///
/// It is the text of the dataset as canonical N-Quads with canonical blank node labels, one line for each quad, sorted
/// by code point (RDFC-1.0 section 5). It also knows the label that each blank node of the dataset was given.
///
/// `Canonical` has no `==`, because the labels it holds belong to one dataset. Compare the texts of
/// [`as_str`](Canonical::as_str) or the [hashes](Canonical::hash).
///
/// ```
/// let document = lekton_nquads::parse("_:someone <http://xmlns.com/foaf/0.1/name> \"Alice\" .")?;
/// let canonical = lekton_canon::canonicalize(&document)?;
/// print!("{canonical}");
/// println!("{}", canonical.hash());
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone)]
pub struct Canonical {
    /// The sorted lines.
    text: String,
    /// Each blank node with its canonical label.
    labels: LabelTable,
    /// The hash function of the run.
    algorithm: HashAlgorithm,
}

impl Canonical {
    /// The sorted lines, the labels that are in them and the hash function that gave the labels.
    pub(crate) const fn new(text: String, labels: LabelTable, algorithm: HashAlgorithm) -> Canonical {
        Canonical { text, labels, algorithm }
    }

    /// The canonical N-Quads. Every line ends with a line feed, and a dataset without quads gives an empty text.
    ///
    /// ```
    /// let document = lekton_nquads::parse("_:a <http://xmlns.com/foaf/0.1/name> \"Alice\" .")?;
    /// let canonical = lekton_canon::canonicalize(&document)?;
    /// assert_eq!(canonical.as_str().lines().count(), 1);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The canonical N-Quads as a `String`, without the labels.
    ///
    /// ```
    /// let text: String = lekton_canon::canonicalize(&lekton_rdf::Document::new())?.into_string();
    /// assert!(text.is_empty());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn into_string(self) -> String {
        self.text
    }

    /// The hash of the canonical N-Quads, with the [`HashAlgorithm`] of the canonicalization.
    ///
    /// ```
    /// let canonical = lekton_canon::canonicalize(&lekton_rdf::Document::new())?;
    /// assert_eq!(
    ///     canonical.hash().to_string(),
    ///     "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn hash(&self) -> DatasetHash {
        let mut hasher = Hasher::new(self.algorithm);
        hasher.update(&self.text);
        DatasetHash::new(hasher.finish())
    }

    /// The canonical label of a blank node of the dataset, such as `c14n0`, without the leading `_:`. It is `None` for a
    /// node that no quad uses and for any other term.
    ///
    /// ```
    /// let document = lekton_nquads::parse("_:alice <http://xmlns.com/foaf/0.1/name> \"Alice\" .")?;
    /// let canonical = lekton_canon::canonicalize(&document)?;
    /// let alice = document.blank_scope().get("alice");
    /// assert_eq!(alice.and_then(|node| canonical.label(node)), Some("c14n0"));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn label(&self, blank: TermId) -> Option<&str> {
        self.labels.get(blank)
    }

    /// Each blank node of the dataset with its canonical label, in the order in which the algorithm issued the labels.
    ///
    /// ```
    /// let document = lekton_nquads::parse("_:alice <http://xmlns.com/foaf/0.1/knows> _:bob .")?;
    /// let canonical = lekton_canon::canonicalize(&document)?;
    /// for (blank, label) in canonical.labels() {
    ///     println!(
    ///         "_:{} became _:{label}",
    ///         document.blank_scope().label(blank).unwrap_or("?")
    ///     );
    /// }
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn labels(&self) -> Labels<'_> {
        self.labels.iter()
    }
}

/// Shows the hash function, the number of bytes of the text and the number of labels. A derive would print the whole dataset.
impl fmt::Debug for Canonical {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Canonical")
            .field("algorithm", &self.algorithm)
            .field("bytes", &self.text.len())
            .field("labels", &self.labels.len())
            .finish()
    }
}

/// The canonical N-Quads.
impl fmt::Display for Canonical {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), f)
    }
}

/// The canonical N-Quads.
impl AsRef<str> for Canonical {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
