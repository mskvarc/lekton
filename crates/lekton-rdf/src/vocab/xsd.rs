//! The XML Schema datatypes that suit RDF (RDF 1.1 Concepts section 5.1), whose namespace is `http://www.w3.org/2001/XMLSchema#`.
//!
//! ```
//! use lekton_rdf::{Document, vocab};
//!
//! let mut document = Document::new();
//! let name = document.string("Alice")?;
//! let born = document.literal("1999-12-31", vocab::xsd::DATE)?;
//! assert_ne!(name, born);
//! # Ok::<(), anyhow::Error>(())
//! ```

use crate::TermId;

/// `xsd:string`, character strings, the datatype of a literal without a datatype or a language tag.
pub const STRING: TermId = TermId::vocabulary(37);
/// `xsd:boolean`, `true` and `false`.
pub const BOOLEAN: TermId = TermId::vocabulary(38);
/// `xsd:decimal`, decimal numbers of arbitrary precision.
pub const DECIMAL: TermId = TermId::vocabulary(39);
/// `xsd:integer`, whole numbers of arbitrary size.
pub const INTEGER: TermId = TermId::vocabulary(40);
/// `xsd:double`, 64-bit floating point numbers.
pub const DOUBLE: TermId = TermId::vocabulary(41);
/// `xsd:float`, 32-bit floating point numbers.
pub const FLOAT: TermId = TermId::vocabulary(42);
/// `xsd:date`, dates, with or without a timezone.
pub const DATE: TermId = TermId::vocabulary(43);
/// `xsd:time`, times of day, with or without a timezone.
pub const TIME: TermId = TermId::vocabulary(44);
/// `xsd:dateTime`, a date and a time, with or without a timezone.
pub const DATE_TIME: TermId = TermId::vocabulary(45);
/// `xsd:dateTimeStamp`, a date and a time with a timezone.
pub const DATE_TIME_STAMP: TermId = TermId::vocabulary(46);
/// `xsd:gYear`, a year of the Gregorian calendar.
pub const G_YEAR: TermId = TermId::vocabulary(47);
/// `xsd:gMonth`, a month of the Gregorian calendar.
pub const G_MONTH: TermId = TermId::vocabulary(48);
/// `xsd:gDay`, a day of the month of the Gregorian calendar.
pub const G_DAY: TermId = TermId::vocabulary(49);
/// `xsd:gYearMonth`, a year and a month of the Gregorian calendar.
pub const G_YEAR_MONTH: TermId = TermId::vocabulary(50);
/// `xsd:gMonthDay`, a month and a day of the Gregorian calendar.
pub const G_MONTH_DAY: TermId = TermId::vocabulary(51);
/// `xsd:duration`, durations.
pub const DURATION: TermId = TermId::vocabulary(52);
/// `xsd:yearMonthDuration`, durations in years and months.
pub const YEAR_MONTH_DURATION: TermId = TermId::vocabulary(53);
/// `xsd:dayTimeDuration`, durations in days, hours, minutes and seconds.
pub const DAY_TIME_DURATION: TermId = TermId::vocabulary(54);
/// `xsd:byte`, whole numbers from -128 to 127.
pub const BYTE: TermId = TermId::vocabulary(55);
/// `xsd:short`, whole numbers that fit in 16 bits with a sign.
pub const SHORT: TermId = TermId::vocabulary(56);
/// `xsd:int`, whole numbers that fit in 32 bits with a sign.
pub const INT: TermId = TermId::vocabulary(57);
/// `xsd:long`, whole numbers that fit in 64 bits with a sign.
pub const LONG: TermId = TermId::vocabulary(58);
/// `xsd:unsignedByte`, whole numbers from 0 to 255.
pub const UNSIGNED_BYTE: TermId = TermId::vocabulary(59);
/// `xsd:unsignedShort`, whole numbers that fit in 16 bits without a sign.
pub const UNSIGNED_SHORT: TermId = TermId::vocabulary(60);
/// `xsd:unsignedInt`, whole numbers that fit in 32 bits without a sign.
pub const UNSIGNED_INT: TermId = TermId::vocabulary(61);
/// `xsd:unsignedLong`, whole numbers that fit in 64 bits without a sign.
pub const UNSIGNED_LONG: TermId = TermId::vocabulary(62);
/// `xsd:positiveInteger`, whole numbers from 1.
pub const POSITIVE_INTEGER: TermId = TermId::vocabulary(63);
/// `xsd:nonNegativeInteger`, whole numbers from 0.
pub const NON_NEGATIVE_INTEGER: TermId = TermId::vocabulary(64);
/// `xsd:negativeInteger`, whole numbers up to -1.
pub const NEGATIVE_INTEGER: TermId = TermId::vocabulary(65);
/// `xsd:nonPositiveInteger`, whole numbers up to 0.
pub const NON_POSITIVE_INTEGER: TermId = TermId::vocabulary(66);
/// `xsd:hexBinary`, bytes written as hexadecimal digits.
pub const HEX_BINARY: TermId = TermId::vocabulary(67);
/// `xsd:base64Binary`, bytes written in Base64.
pub const BASE64_BINARY: TermId = TermId::vocabulary(68);
/// `xsd:anyURI`, IRI references as text.
pub const ANY_URI: TermId = TermId::vocabulary(69);
/// `xsd:language`, language tags as text.
pub const LANGUAGE: TermId = TermId::vocabulary(70);
/// `xsd:normalizedString`, strings without tabs and line breaks.
pub const NORMALIZED_STRING: TermId = TermId::vocabulary(71);
/// `xsd:token`, strings without tabs, line breaks, repeated spaces and spaces at either end.
pub const TOKEN: TermId = TermId::vocabulary(72);
/// `xsd:NMTOKEN`, XML name tokens.
pub const NMTOKEN: TermId = TermId::vocabulary(73);
/// `xsd:Name`, XML names.
pub const NAME: TermId = TermId::vocabulary(74);
/// `xsd:NCName`, XML names without a colon.
pub const NC_NAME: TermId = TermId::vocabulary(75);
