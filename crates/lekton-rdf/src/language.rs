//! Language tags of literals.

use crate::{TermError, error::term::defect::Grammar};
use alloc::borrow::Cow;
use core::{
    fmt,
    hash::{Hash, Hasher},
};
use endonym::tag;

/// A well-formed BCP 47 language tag, as a language-tagged literal has it (RDF 1.1 Concepts section 3.3).
///
/// A tag is checked once, by [`LanguageTag::new`], and then marks any number of literals. Two tags that differ only in
/// the case of their letters are equal. A dictionary keeps tags in lowercase, which RDF 1.1 Concepts allows and RDFC-1.0
/// advises, so a tag read back from a literal is lowercase. One that was added as `de-AT` reads as `de-at`.
///
/// ```
/// use lekton_rdf::{Document, LanguageTag};
///
/// let mut document = Document::new();
/// let german = LanguageTag::new("de")?;
/// let hello = document.lang_literal("hallo", german)?;
/// let world = document.lang_literal("Welt", german)?;
/// assert_ne!(hello, world);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct LanguageTag<'a>(&'a str);

impl<'a> LanguageTag<'a> {
    /// Checks a language tag.
    ///
    /// The tag has to be well-formed after BCP 47 (RFC 5646 section 2.2.9). Whether its subtags are registered is not
    /// checked. A tag has at most 65,535 bytes, although RFC 5646 sets no limit.
    ///
    /// ```
    /// use lekton_rdf::{LanguageTag, TermErrorKind};
    ///
    /// assert_eq!(LanguageTag::new("en-GB")?, LanguageTag::new("en-gb")?);
    ///
    /// let refused = LanguageTag::new("not a tag").err();
    /// assert_eq!(
    ///     refused.map(|error| error.kind()),
    ///     Some(TermErrorKind::InvalidLanguageTag)
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The text is not a well-formed language tag, or it has more than 65,535 bytes
    /// ([`InvalidLanguageTag`](crate::TermErrorKind::InvalidLanguageTag)).
    pub fn new(text: &'a str) -> Result<LanguageTag<'a>, TermError> {
        match tag::LanguageTag::parse(text) {
            Ok(_) => Ok(LanguageTag(text)),
            Err(rejected) if matches!(rejected.error().kind(), tag::ParseErrorKind::TooLong) => Err(TermError::long_language_tag(text)),
            Err(rejected) => Err(TermError::invalid(Grammar::LanguageTag, text, rejected.error().offset())),
        }
    }

    /// The tag as a dictionary keeps it.
    pub(crate) fn to_lowercase(self) -> Cow<'a, str> {
        if self.0.bytes().any(|byte| byte.is_ascii_uppercase()) {
            Cow::Owned(self.0.to_ascii_lowercase())
        } else {
            Cow::Borrowed(self.0)
        }
    }

    /// The tag of a literal, which was checked before a dictionary kept it.
    pub(crate) const fn stored(tag: &'a str) -> LanguageTag<'a> {
        LanguageTag(tag)
    }

    /// The tag as text. It is what [`new`](LanguageTag::new) was given, or lowercase if the tag was read from a
    /// literal.
    ///
    /// ```
    /// use lekton_rdf::LanguageTag;
    ///
    /// assert_eq!(LanguageTag::new("en-GB")?.as_str(), "en-GB");
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'a str {
        self.0
    }
}

impl fmt::Display for LanguageTag<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.0, f)
    }
}

/// Shows the text as a string does.
impl fmt::Debug for LanguageTag<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.0, f)
    }
}

impl AsRef<str> for LanguageTag<'_> {
    fn as_ref(&self) -> &str {
        self.0
    }
}

/// Compares without regard to the case of the letters.
impl PartialEq for LanguageTag<'_> {
    fn eq(&self, other: &Self) -> bool {
        self == other.0
    }
}

impl Eq for LanguageTag<'_> {}

/// Compares without regard to the case of the letters.
impl PartialEq<str> for LanguageTag<'_> {
    fn eq(&self, other: &str) -> bool {
        self.0.eq_ignore_ascii_case(other)
    }
}

/// Compares without regard to the case of the letters.
impl PartialEq<&str> for LanguageTag<'_> {
    fn eq(&self, other: &&str) -> bool {
        self == *other
    }
}

/// Written by hand to agree with the equality.
impl Hash for LanguageTag<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for byte in self.0.bytes() {
            state.write_u8(byte.to_ascii_lowercase());
        }
        state.write_u8(0xFF);
    }
}

#[cfg(test)]
mod tests;
