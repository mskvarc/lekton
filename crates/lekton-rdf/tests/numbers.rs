//! Numbers as literals.

use lekton_rdf::{
    Document,
    TermRef,
    term::{Integer, LiteralRef},
    vocab::xsd,
};

#[test]
fn an_integer_is_the_literal_with_its_digits() -> anyhow::Result<()> {
    let mut document = Document::new();
    assert_eq!(document.get_integer(42), None);
    assert!(document.dictionary().is_empty());
    let answer = document.integer(42)?;
    assert_eq!(document.literal("42", xsd::INTEGER)?, answer);
    assert_eq!((document.integer(42_u8)?, document.integer(42_i64)?), (answer, answer));
    assert_eq!(document.get_integer(42_u64), Some(answer));
    assert_eq!(document.dictionary().len(), 1);
    Ok(())
}

/// XML Schema 1.1 Part 2 section 3.4.13 has these texts.
#[test]
fn an_integer_of_every_type_is_written_with_its_digits_alone() {
    for (number, text) in [
        (Integer::from(i8::MIN), "-128"),
        (Integer::from(i16::MIN), "-32768"),
        (Integer::from(i32::MIN), "-2147483648"),
        (Integer::from(i64::MIN), "-9223372036854775808"),
        (Integer::from(i128::MIN), "-170141183460469231731687303715884105728"),
        (Integer::from(-7_isize), "-7"),
        (Integer::from(0), "0"),
        (Integer::from(u8::MAX), "255"),
        (Integer::from(u16::MAX), "65535"),
        (Integer::from(u32::MAX), "4294967295"),
        (Integer::from(u64::MAX), "18446744073709551615"),
        (Integer::from(7_usize), "7"),
    ] {
        assert_eq!(number.to_string(), text);
    }
    assert_eq!(Integer::from(usize::MAX).to_string(), usize::MAX.to_string());
    assert_eq!(Integer::from(isize::MIN).to_string(), isize::MIN.to_string());
}

/// RDF 1.1 Concepts section 3.3 compares the lexical forms and not the values.
#[test]
fn another_spelling_or_datatype_of_a_number_is_another_term() -> anyhow::Result<()> {
    let mut document = Document::new();
    document.literal("042", xsd::INTEGER)?;
    document.literal("42", xsd::INT)?;
    assert_eq!(document.get_integer(42), None);
    let spelled = document.literal("21.5", xsd::DOUBLE)?;
    assert_ne!(document.double(21.5)?, spelled);
    Ok(())
}

#[test]
fn a_double_reads_back_as_the_same_number() -> anyhow::Result<()> {
    let mut document = Document::new();
    for value in [21.5, -0.0, 1e300, f64::MIN_POSITIVE, 0.1 + 0.2] {
        let id = document.double(value)?;
        let literal = document.resolve(id).and_then(TermRef::as_literal);
        assert_eq!(literal.map(LiteralRef::datatype), Some(xsd::DOUBLE));
        let text = literal.map(LiteralRef::lexical).unwrap_or_default();
        assert_eq!(text.parse::<f64>()?.to_bits(), value.to_bits());
    }
    Ok(())
}

/// XML Schema 1.1 Part 2 section 3.3.5.2 has these texts for what is no finite number. Those of Rust differ.
#[test]
fn a_double_that_is_no_finite_number_is_spelled_as_xml_schema_does() -> anyhow::Result<()> {
    let mut document = Document::new();
    for (value, text) in [(f64::INFINITY, "INF"), (f64::NEG_INFINITY, "-INF"), (f64::NAN, "NaN")] {
        assert_eq!(document.double(value)?, document.literal(text, xsd::DOUBLE)?);
    }
    Ok(())
}
