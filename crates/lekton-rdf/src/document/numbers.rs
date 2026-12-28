//! Numbers as the literals of a document.

use crate::{Document, TermError, TermId, term::Integer, vocab::xsd};
use alloc::{
    format,
    string::{String, ToString},
};

impl Document {
    /// Adds a whole number, or finds the one that is there. It is a literal with the datatype `xsd:integer`.
    ///
    /// The text is the canonical one of XML Schema 1.1 Part 2 section 3.4.13, which has no plus sign and no zeros in front.
    /// Another derived datatype, such as `xsd:long`, makes another term, which [`literal`](Document::literal) adds.
    ///
    /// Every integer type of Rust but [`u128`] is accepted, a `usize` such as the length of a list included. A `bool` is not,
    /// because its literal has the datatype [`BOOLEAN`](crate::vocab::xsd::BOOLEAN), which [`literal`](Document::literal) adds.
    ///
    /// ```
    /// use lekton_rdf::{Document, vocab};
    ///
    /// let mut document = Document::new();
    /// let age = document.integer(42)?;
    /// assert_eq!(document.literal("42", vocab::xsd::INTEGER)?, age);
    ///
    /// let year: u16 = 1984;
    /// let year = document.integer(year)?;
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The dictionary is full ([`Capacity`](crate::TermErrorKind::Capacity)).
    pub fn integer(&mut self, value: impl Into<Integer>) -> Result<TermId, TermError> {
        self.literal(&value.into().to_string(), xsd::INTEGER)
    }

    /// Adds a floating point number, or finds the one that is there. It is a literal with the datatype `xsd:double`.
    ///
    /// The text is spelled as XML Schema 1.1 Part 2 section 3.3.5 does in its canonical form, with one digit before the point
    /// and an exponent, so `42.0` becomes `4.2E1`. It has the fewest digits that give the same number back. The values that
    /// are no finite number are `INF`, `-INF` and `NaN`.
    ///
    /// ```
    /// use lekton_rdf::Document;
    ///
    /// let mut document = Document::new();
    /// let temperature = document.double(21.5)?;
    /// assert_eq!(
    ///     temperature.display(&document).to_string(),
    ///     "\"2.15E1\"^^<http://www.w3.org/2001/XMLSchema#double>"
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// Terms are compared as text, and a file can spell the same number as `21.5`, which is another term. A program that looks for
    /// a number therefore parses the text of each literal and compares the numbers.
    ///
    /// A price or a measured length is exact in decimal digits and seldom in an [`f64`]. Its text is added with
    /// [`literal`](Document::literal) and the datatype [`DECIMAL`](crate::vocab::xsd::DECIMAL).
    ///
    /// # Errors
    ///
    /// The dictionary is full ([`Capacity`](crate::TermErrorKind::Capacity)).
    pub fn double(&mut self, value: f64) -> Result<TermId, TermError> {
        self.literal(&double_text(value), xsd::DOUBLE)
    }

    /// The id of the literal that [`integer`](Document::integer) adds for a number, or `None` if the document does not have it.
    /// Nothing is added.
    ///
    /// Terms are compared as text, so `"042"` is not found for 42, and neither is `"42"` with another datatype than `xsd:integer`.
    ///
    /// ```
    /// use lekton_rdf::{Document, Pattern};
    ///
    /// fn print_aged(document: &Document, age: u32) {
    ///     let Some(age) = document.get_integer(age) else {
    ///         return;
    ///     };
    ///     for person in document.subjects(Pattern::ANY.object(age)) {
    ///         println!("{}", person.display(document));
    ///     }
    /// }
    /// ```
    #[must_use]
    pub fn get_integer(&self, value: impl Into<Integer>) -> Option<TermId> {
        self.get_literal(&value.into().to_string(), xsd::INTEGER)
    }
}

/// A text of an `xsd:double`.
fn double_text(value: f64) -> String {
    if value.is_infinite() {
        let text = if value.is_sign_positive() { "INF" } else { "-INF" };
        return String::from(text);
    }
    let text = format!("{value:E}");
    // Rust leaves out the point of a mantissa with one digit. A value that is not a number has neither a point nor an exponent.
    if text.contains('.') { text } else { text.replacen('E', ".0E", 1) }
}

#[cfg(test)]
mod tests;
