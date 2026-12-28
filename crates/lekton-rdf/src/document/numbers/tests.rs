//! The texts of numbers.

use crate::document::numbers::double_text;
use proptest::prelude::*;

/// XML Schema 1.1 Part 2 section 3.3.5 and the function `doubleCanonicalMap` of its appendix E.
#[test]
fn a_double_has_one_digit_before_the_point_and_an_exponent() {
    for (value, text) in [
        (0.0, "0.0E0"),
        (-0.0, "-0.0E0"),
        (1.0, "1.0E0"),
        (-42.0, "-4.2E1"),
        (0.1, "1.0E-1"),
        (21.5, "2.15E1"),
        (1e21, "1.0E21"),
        (0.1 + 0.2, "3.0000000000000004E-1"),
        (f64::MAX, "1.7976931348623157E308"),
        (f64::from_bits(1), "5.0E-324"),
        (f64::INFINITY, "INF"),
        (f64::NEG_INFINITY, "-INF"),
        (f64::NAN, "NaN"),
        (-f64::NAN, "NaN"),
    ] {
        assert_eq!(double_text(value), text);
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: if cfg!(miri) { 4 } else { 512 }, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn the_text_of_a_double_gives_the_same_number_back(value in any::<u64>().prop_map(f64::from_bits).prop_filter("finite", |value| value.is_finite())) {
        let text = double_text(value);
        let (mantissa, exponent) = text.split_once('E').unwrap();
        let digits = mantissa.trim_start_matches('-');
        prop_assert!(digits.len() >= 3 && digits.as_bytes()[1] == b'.', "{text}");
        prop_assert!(exponent.parse::<i32>().is_ok(), "{text}");
        prop_assert_eq!(text.parse::<f64>().unwrap().to_bits(), value.to_bits());
    }
}
