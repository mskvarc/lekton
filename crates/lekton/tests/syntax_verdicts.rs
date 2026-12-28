//! More texts that are, or are not, N-Triples or N-Quads, with the verdict of each.
#![cfg(feature = "nquads")]

use anyhow::Context;
use lekton::nquads::{Options, ParseErrorKind, Syntax};
use lekton_oracles::suite;
use std::{fs, path::Path};

/// What a parser says about a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    /// The file is read.
    Accepted,
    /// The file is not UTF-8, so it is no text.
    NoText,
    /// The text is refused.
    Refused(ParseErrorKind),
}

/// What the parser of the format that a file is named after says about it.
fn answer(file: &Path) -> anyhow::Result<Answer> {
    let bytes = fs::read(file)?;
    let Ok(text) = str::from_utf8(&bytes) else {
        return Ok(Answer::NoText);
    };
    let is_nquads = file.extension().is_some_and(|extension| extension == "nq");
    let syntax = if is_nquads { Syntax::NQuads } else { Syntax::NTriples };
    Ok(match Options::new().syntax(syntax).parse(text) {
        Ok(_) => Answer::Accepted,
        Err(error) => Answer::Refused(error.kind()),
    })
}

#[test]
fn every_syntax_case_is_accepted_or_refused_as_it_says() -> anyhow::Result<()> {
    let folder = suite::root().join("oxigraph-syntax");
    let cases = fs::read_to_string(folder.join("cases.tsv"))?;
    let mut wrong = Vec::new();
    for case in cases.lines() {
        let (file, verdict) = case.split_once('\t').context("a case has a file name and a verdict")?;
        let expected = match verdict {
            "accept" => true,
            "reject" => false,
            other => anyhow::bail!("{other} is no verdict"),
        };
        if (answer(&folder.join(file))? == Answer::Accepted) != expected {
            wrong.push(file);
        }
    }
    assert_eq!(wrong, Vec::<&str>::new());
    assert_eq!(cases.lines().count(), 48);
    Ok(())
}

#[test]
fn every_syntax_case_of_rdf_1_2_is_refused_and_the_valid_ones_for_their_version() -> anyhow::Result<()> {
    for (format, count, valid) in [("n-triples", 34, 8), ("n-quads", 31, 7)] {
        let folder = suite::root().join("rdf12-syntax").join(format);
        let cases = fs::read_to_string(folder.join("cases.tsv"))?;
        let mut kinds = Vec::new();
        for case in cases.lines() {
            let (file, verdict) = case.split_once('\t').context("a case has a file name and a verdict")?;
            let answer = answer(&folder.join(file))?;
            assert_ne!(answer, Answer::Accepted, "{format}/{file}");
            if verdict == "rdf12" {
                kinds.push(answer);
            }
        }
        assert_eq!((cases.lines().count(), kinds.len()), (count, valid), "{format}");
        assert!(
            kinds.iter().all(|kind| *kind == Answer::Refused(ParseErrorKind::Rdf12Syntax)),
            "{format}: {kinds:?}"
        );
    }
    Ok(())
}
