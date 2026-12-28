//! The expected results of the W3C evaluation tests of Turtle, `TriG` and RDF/XML, read and written again.
#![cfg(feature = "nquads")]

use lekton::{nquads::parse, rdf::iso};
use lekton_oracles::suite;
use std::fs;

#[test]
fn every_expected_result_is_read_and_survives_being_written() -> anyhow::Result<()> {
    for (format, count) in [("rdf-turtle", 109), ("rdf-trig", 109), ("rdf-xml", 132)] {
        let folder = suite::root().join("extra-valid").join(format);
        let cases = fs::read_to_string(folder.join("cases.tsv"))?;
        for case in cases.lines() {
            let Some(file) = case.strip_suffix("\taccept") else {
                anyhow::bail!("{case} is no case")
            };
            let read = parse(&fs::read_to_string(folder.join(file))?);
            assert!(read.is_ok(), "{format}/{file}: {read:?}");
            let read = read?;
            let again = parse(&read.to_string())?;
            assert!(iso::isomorphic(&read, &again)?, "{format}/{file}");
        }
        assert_eq!(cases.lines().count(), count, "{format}");
    }
    Ok(())
}
