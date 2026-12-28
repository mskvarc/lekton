//! How identifiers are written.

use crate::canonicalization::identifier::Identifier;
use alloc::{format, string::String, vec::Vec};

#[test]
fn identifiers_are_written_and_ordered_as_texts() {
    let powers = (0..=usize::MAX.ilog10()).map(|exponent| 10_usize.pow(exponent));
    let numbers: Vec<usize> = (0..120)
        .chain(powers.flat_map(|power| [power - 1, power, power + 1]))
        .chain([usize::MAX - 1, usize::MAX])
        .collect();
    let identifiers: Vec<Identifier> = numbers
        .iter()
        .flat_map(|number| [Identifier::Temporary(*number), Identifier::Canonical(*number)])
        .collect();
    for one in &identifiers {
        let mut text = Vec::from(*b"before ");
        one.write(&mut text);
        assert_eq!(String::from_utf8(text).unwrap(), format!("before {one}"));
        for other in &identifiers {
            let texts = [format!("{one}_:"), format!("{other}_:")];
            assert_eq!(one.cmp(other), texts[0].cmp(&texts[1]), "{one} and {other}");
        }
    }
}
