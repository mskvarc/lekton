//! The test files of other libraries and large files of real data, which `tests/corpus/fetch.sh` brings, read by `lekton`, by the grammar
//! and by another parser.
#![cfg(feature = "nquads")]

use anyhow::Context;
use lekton::{
    nquads::{ParseErrorKind, parse},
    rdf::{Document, Pattern, Quad, iso},
};
use lekton_oracles::{
    corpus::{files, source, text},
    grammar::Format,
    messages::messages,
    parallel,
    readers::{Readers, read_with_other_parser},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// The names of files with N-Triples and N-Quads.
const LINES: [&str; 3] = [".nt", ".nq", ".nquads"];

/// The format that the name of a file tells. The data of the web has none in its name, and it is N-Quads.
fn format(path: &Path) -> Format {
    let name = path.to_string_lossy();
    let is_triples = Path::new(name.trim_end_matches(".gz")).extension().is_some_and(|extension| extension == "nt");
    if is_triples { Format::NTriples } else { Format::NQuads }
}

/// The results of a check for each path. So many threads share them.
fn check_each<T: Send>(paths: &[PathBuf], threads: usize, check: impl Fn(&Path) -> anyhow::Result<T> + Sync) -> anyhow::Result<Vec<T>> {
    let results = parallel::map(paths, threads, |path| check(path).with_context(|| path.display().to_string()));
    results.into_iter().collect()
}

/// The files that upstream calls good and `lekton` refuses, each with a file of the same kind beside it that `lekton` reads.
///
/// Two have an IRI with a character that RFC 3987 does not allow, one an IRI in which `%` has no digits after it, and one a language
/// tag with a subtag of nine characters.
const GOOD_BUT_INVALID: [&str; 4] = ["test-escapes.nt", "test-uri-escape.nt", "test-local-name-escapes.nt", "test-lang.nt"];

#[test]
fn files_of_other_suites_are_read_alike() -> anyhow::Result<()> {
    let readers = Readers::new()?;
    for (name, expected) in [
        ("jena", (12, 3)),
        ("raptor", (388, 78)),
        ("rdf-tests", (643, 233)),
        ("rdflib", (1256, 102)),
        ("serd", (399, 128)),
    ] {
        let Some(folder) = source(name) else { return Ok(()) };
        let verdicts = check_each(&files(&folder, &LINES)?, 4, |path| {
            // A text of RDF is UTF-8.
            let Ok(text) = String::from_utf8(fs::read(path)?) else {
                return Ok(false);
            };
            let is_read = readers.read(&text, format(path))?.is_ok();
            let file = path.file_name().map(|name| name.to_string_lossy()).unwrap_or_default();
            let kind = path.parent().and_then(Path::file_name).map(|name| name.to_string_lossy()).unwrap_or_default();
            if name == "serd" && matches!(&*kind, "good" | "perfect" | "big" | "bad" | "eof") {
                let is_good = !matches!(&*kind, "bad" | "eof") && !GOOD_BUT_INVALID.contains(&&*file);
                anyhow::ensure!(is_read == is_good, "upstream says otherwise");
            }
            Ok(is_read)
        })?;
        let read = verdicts.iter().filter(|is_read| **is_read).count();
        assert_eq!((read, verdicts.len() - read), expected, "{name}");
    }
    Ok(())
}

/// The sources with large files, each with the number of its statements and of the lines that need RDF 1.2.
const LARGE: [(&str, usize, usize); 17] = [
    ("rdf4j", 80_929, 0),
    ("river-assist-iot-weather-graphs", 1_160_000, 0),
    ("river-citypulse-traffic-graphs", 370_000, 0),
    ("river-digital-agenda-indicators", 82_424, 0),
    ("river-linked-spending", 158_342, 0),
    ("river-lod-katrina", 198_649, 0),
    ("river-muziekweb", 51_721, 0),
    ("river-nanopubs", 340_000, 0),
    ("river-officegraph", 61_674, 0),
    ("river-openaire-lod", 193_178, 0),
    ("river-osm2rdf-denmark", 300_656, 0),
    ("river-politiquices", 90_000, 0),
    ("river-yago-annotated-facts", 22_980, 22_980),
    ("schema-org", 46_325, 0),
    ("web-lakes", 35_276, 0),
    ("web-mountains", 232_960, 0),
    ("web-rivers", 170_020, 0),
];

/// The text without the lines that need RDF 1.2, and the number of these. All readers have to refuse each of them alone.
fn without_rdf_1_2(readers: &Readers, text: &str, format: Format) -> anyhow::Result<(String, usize)> {
    let (mut rest, mut kept, mut refused) = (text, String::with_capacity(text.len()), 0);
    while let Err(error) = read_with_other_parser(rest, format)? {
        let (before, after) = rest.split_at_checked(error.span().start).context("the place of an error is in the text")?;
        let start = before.rfind('\n').map_or(0, |end| end + 1);
        let end = before.len() + after.find('\n').map_or(after.len(), |end| end + 1);
        let verdict = readers.read(rest.get(start..end).unwrap_or_default(), format)?;
        anyhow::ensure!(verdict == Err(ParseErrorKind::Rdf12Syntax), "{error}, and the line alone gives {verdict:?}");
        kept.push_str(rest.get(..start).unwrap_or_default());
        rest = rest.get(end..).unwrap_or_default();
        refused += 1;
    }
    Ok((kept + rest, refused))
}

/// Compares some patterns that a document has quads for with a look at every quad.
fn check_patterns(document: &Document) {
    let quads: Vec<Quad> = document.iter().collect();
    for quad in quads.iter().step_by(quads.len() / 7 + 1) {
        for bound in 1..16_u8 {
            let mut pattern = Pattern::ANY;
            let mut parts: Vec<fn(&Quad, &Quad) -> bool> = Vec::new();
            if bound & 1 != 0 {
                pattern = pattern.subject(quad.subject());
                parts.push(|one, other| one.subject() == other.subject());
            }
            if bound & 2 != 0 {
                pattern = pattern.predicate(quad.predicate());
                parts.push(|one, other| one.predicate() == other.predicate());
            }
            if bound & 4 != 0 {
                pattern = pattern.object(quad.object());
                parts.push(|one, other| one.object() == other.object());
            }
            if bound & 8 != 0 {
                pattern = pattern.graph(quad.graph());
                parts.push(|one, other| one.graph() == other.graph());
            }
            let mut found: Vec<Quad> = document.scan(pattern).collect();
            found.sort_unstable();
            let mut expected: Vec<Quad> = quads.iter().filter(|other| parts.iter().all(|part| part(quad, other))).copied().collect();
            expected.sort_unstable();
            assert!(found == expected, "{} quads instead of {} for {pattern:?}", found.len(), expected.len());
        }
    }
}

#[test]
fn large_files_are_read_written_and_searched_alike() -> anyhow::Result<()> {
    let readers = Readers::new()?;
    let Some(sources) = LARGE.iter().map(|(name, ..)| source(name)).collect::<Option<Vec<PathBuf>>>() else {
        return Ok(());
    };
    // A few at a time, because each needs several times the memory of its text.
    let counts = check_each(&sources, 3, |folder| {
        let mut counts = (0, 0);
        for path in files(folder, &[".nt", ".nq", ".gz"])? {
            let messages: String = messages(&text(&path)?).collect();
            let (text, refused) = without_rdf_1_2(&readers, &messages, format(&path))?;
            drop(messages);
            let count = read_with_other_parser(&text, format(&path))??;
            counts = (counts.0 + count, counts.1 + refused);
            let document = parse(&text)?;
            drop(text);
            check_patterns(&document);
            let written = document.to_string();
            assert_eq!(read_with_other_parser(&written, Format::NQuads)??, document.len());
            assert!(iso::isomorphic(&document, &parse(&written)?)?);
        }
        Ok(counts)
    })?;
    for ((name, statements, refused), count) in LARGE.iter().zip(counts) {
        assert_eq!(count, (*statements, *refused), "{name}");
    }
    Ok(())
}
