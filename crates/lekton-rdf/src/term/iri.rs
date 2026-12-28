//! The text of an IRI held by a dictionary.

use core::fmt;

/// An IRI with a scheme, borrowed from a dictionary (RDF 1.1 Concepts section 3.2).
///
/// IRIs compare as text, character by character, and are never normalized. The text is valid after RFC 3987, because
/// [`Dictionary::iri`](crate::Dictionary::iri) refuses anything else. An `IriStr` compares with a string on the right of
/// `==`.
///
/// ```
/// use lekton_rdf::{Document, TermRef};
///
/// let mut document = Document::new();
/// let alice = document.iri("http://example.com/alice")?;
/// if let Some(TermRef::Iri(iri)) = document.resolve(alice) {
///     assert_eq!(iri, "http://example.com/alice");
///     assert_eq!(
///         iri.as_str().strip_prefix("http://example.com/"),
///         Some("alice")
///     );
/// }
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IriStr<'a>(&'a str);

impl<'a> IriStr<'a> {
    /// The view of an IRI that was checked before a dictionary kept it.
    pub(crate) const fn new(text: &'a str) -> IriStr<'a> {
        IriStr(text)
    }

    /// The IRI as text, borrowed for as long as the dictionary is.
    ///
    /// ```
    /// use lekton_rdf::{Dictionary, TermRef, vocab};
    ///
    /// let dictionary = Dictionary::new();
    /// let text = dictionary
    ///     .resolve(vocab::rdf::NIL)
    ///     .and_then(TermRef::as_iri)
    ///     .map(|iri| iri.as_str());
    /// assert_eq!(text, Some("http://www.w3.org/1999/02/22-rdf-syntax-ns#nil"));
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'a str {
        self.0
    }
}

impl fmt::Display for IriStr<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.0, f)
    }
}

/// Shows the text as a string does.
impl fmt::Debug for IriStr<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.0, f)
    }
}

impl AsRef<str> for IriStr<'_> {
    fn as_ref(&self) -> &str {
        self.0
    }
}

impl PartialEq<str> for IriStr<'_> {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for IriStr<'_> {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}
