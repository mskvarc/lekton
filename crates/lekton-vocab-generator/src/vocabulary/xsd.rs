//! The XML Schema datatypes that suit RDF (RDF 1.1 Concepts section 5.1).

use crate::vocabulary::{Term, Vocabulary};

/// The XML Schema datatypes that suit RDF (RDF 1.1 Concepts section 5.1).
pub(crate) static XSD: Vocabulary = Vocabulary {
    title: "The XML Schema datatypes that suit RDF (RDF 1.1 Concepts section 5.1)",
    prefix: "xsd",
    namespace: "http://www.w3.org/2001/XMLSchema#",
    example: EXAMPLE,
    terms: &[
        Term::new(
            37,
            "STRING",
            "string",
            "character strings, the datatype of a literal without a datatype or a language tag",
        ),
        Term::new(38, "BOOLEAN", "boolean", "`true` and `false`"),
        Term::new(39, "DECIMAL", "decimal", "decimal numbers of arbitrary precision"),
        Term::new(40, "INTEGER", "integer", "whole numbers of arbitrary size"),
        Term::new(41, "DOUBLE", "double", "64-bit floating point numbers"),
        Term::new(42, "FLOAT", "float", "32-bit floating point numbers"),
        Term::new(43, "DATE", "date", "dates, with or without a timezone"),
        Term::new(44, "TIME", "time", "times of day, with or without a timezone"),
        Term::new(45, "DATE_TIME", "dateTime", "a date and a time, with or without a timezone"),
        Term::new(46, "DATE_TIME_STAMP", "dateTimeStamp", "a date and a time with a timezone"),
        Term::new(47, "G_YEAR", "gYear", "a year of the Gregorian calendar"),
        Term::new(48, "G_MONTH", "gMonth", "a month of the Gregorian calendar"),
        Term::new(49, "G_DAY", "gDay", "a day of the month of the Gregorian calendar"),
        Term::new(50, "G_YEAR_MONTH", "gYearMonth", "a year and a month of the Gregorian calendar"),
        Term::new(51, "G_MONTH_DAY", "gMonthDay", "a month and a day of the Gregorian calendar"),
        Term::new(52, "DURATION", "duration", "durations"),
        Term::new(53, "YEAR_MONTH_DURATION", "yearMonthDuration", "durations in years and months"),
        Term::new(54, "DAY_TIME_DURATION", "dayTimeDuration", "durations in days, hours, minutes and seconds"),
        Term::new(55, "BYTE", "byte", "whole numbers from -128 to 127"),
        Term::new(56, "SHORT", "short", "whole numbers that fit in 16 bits with a sign"),
        Term::new(57, "INT", "int", "whole numbers that fit in 32 bits with a sign"),
        Term::new(58, "LONG", "long", "whole numbers that fit in 64 bits with a sign"),
        Term::new(59, "UNSIGNED_BYTE", "unsignedByte", "whole numbers from 0 to 255"),
        Term::new(60, "UNSIGNED_SHORT", "unsignedShort", "whole numbers that fit in 16 bits without a sign"),
        Term::new(61, "UNSIGNED_INT", "unsignedInt", "whole numbers that fit in 32 bits without a sign"),
        Term::new(62, "UNSIGNED_LONG", "unsignedLong", "whole numbers that fit in 64 bits without a sign"),
        Term::new(63, "POSITIVE_INTEGER", "positiveInteger", "whole numbers from 1"),
        Term::new(64, "NON_NEGATIVE_INTEGER", "nonNegativeInteger", "whole numbers from 0"),
        Term::new(65, "NEGATIVE_INTEGER", "negativeInteger", "whole numbers up to -1"),
        Term::new(66, "NON_POSITIVE_INTEGER", "nonPositiveInteger", "whole numbers up to 0"),
        Term::new(67, "HEX_BINARY", "hexBinary", "bytes written as hexadecimal digits"),
        Term::new(68, "BASE64_BINARY", "base64Binary", "bytes written in Base64"),
        Term::new(69, "ANY_URI", "anyURI", "IRI references as text"),
        Term::new(70, "LANGUAGE", "language", "language tags as text"),
        Term::new(71, "NORMALIZED_STRING", "normalizedString", "strings without tabs and line breaks"),
        Term::new(
            72,
            "TOKEN",
            "token",
            "strings without tabs, line breaks, repeated spaces and spaces at either end",
        ),
        Term::new(73, "NMTOKEN", "NMTOKEN", "XML name tokens"),
        Term::new(74, "NAME", "Name", "XML names"),
        Term::new(75, "NC_NAME", "NCName", "XML names without a colon"),
    ],
};

/// The example in the documentation of the module.
const EXAMPLE: &str = r#"use lekton_rdf::{Document, vocab};

let mut document = Document::new();
let name = document.string("Alice")?;
let born = document.literal("1999-12-31", vocab::xsd::DATE)?;
assert_ne!(name, born);
# Ok::<(), anyhow::Error>(())"#;
