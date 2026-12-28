//! Input that is made to be slow or to break the reader. Every text is made when the test runs.

use lekton_nquads::{Options, ParseError, ParseErrorKind, Syntax};
use lekton_rdf::{Dictionary, Document, Indexes};
use proptest::{
    collection::vec,
    prelude::{ProptestConfig, any, prop_assert, proptest},
    sample::select,
};

/// Both syntaxes.
const BOTH: [Syntax; 2] = [Syntax::NTriples, Syntax::NQuads];

/// The length of a line that no sensible document has. A reader that needs quadratic time would not finish it.
const LONG: usize = if cfg!(miri) { 1_000 } else { 100_000_000 };

/// The length of the other long texts, which are read piece by piece and still far too long for quadratic time.
const MANY: usize = LONG / 400;

/// A statement with every kind of term and every kind of escape.
const RICH: &str = concat!(
    "_:sub.ject <http://e.x/p",
    r"\",
    "u00E9> \"a",
    r"\",
    "t",
    r"\",
    "\"b",
    r"\",
    "U0001F600 \u{e9}\u{1F600}\"@en-GB .\n",
    "<http://e.x/s> <http://e.x/p> \"1\"^^<http://e.x/d> . # comment \u{e9}\r\n",
);

/// Reads a text of a syntax.
fn parse(text: &str, syntax: Syntax) -> Result<Document, ParseError> {
    Options::new().syntax(syntax).indexes(Indexes::MINIMAL).parse(text)
}

/// The kind of the mistake in a text, or `None` for a good one.
fn kind(text: &str, syntax: Syntax) -> Option<ParseErrorKind> {
    parse(text, syntax).err().map(|error| error.kind())
}

#[test]
fn a_line_of_a_hundred_million_bytes_is_read() {
    let run = "a".repeat(LONG);
    for (before, after, expected) in [
        ("_:a <http://e.x/p> \"", "\" .", None),
        ("_:a <http://e.x/p> \"", "", Some(ParseErrorKind::Unterminated)),
        ("_:a <http://e.x/p> <", "", Some(ParseErrorKind::Unterminated)),
        ("_:a <http://e.x/p> _:", " .", None),
        ("# ", "", None),
    ] {
        assert_eq!(kind(&format!("{before}{run}{after}"), Syntax::NQuads), expected, "{before}..{after}");
    }
}

#[test]
fn what_repeats_many_times_is_read_in_linear_time() {
    for (before, repeated, after, expected) in [
        ("_:a <http://e.x/p> \"", r"\n", "\" .", None),
        ("_:a <http://e.x/p> \"", "\u{e9}", "\" .", None),
        ("_:a <http://e.x/", "/..", "> _:b .", None),
        ("_:a", "\u{e9}", " <http://e.x/p> _:b .", None),
        ("_:a", ".", " <http://e.x/p> _:b .", Some(ParseErrorKind::UnexpectedToken)),
        ("_:a <http://e.x/p> \"b\"@en", "-a", " .", Some(ParseErrorKind::InvalidLanguageTag)),
        ("_:a", " ", "<http://e.x/p> _:b .", None),
        ("", "\n", "", None),
        ("", "\r", ".", Some(ParseErrorKind::UnexpectedToken)),
        ("", "#\n", ".", Some(ParseErrorKind::UnexpectedToken)),
        ("_:a <http://e.x/p> _:b ", ".", "", Some(ParseErrorKind::UnexpectedToken)),
        ("", "_:a <http://e.x/p> _:b .\n", ".", Some(ParseErrorKind::UnexpectedToken)),
    ] {
        let text = format!("{before}{}{after}", repeated.repeat(MANY / repeated.len()));
        for syntax in BOTH {
            assert_eq!(kind(&text, syntax), expected, "{before}{repeated}{after}");
        }
    }
}

#[test]
fn a_file_of_only_quotes_is_refused_at_its_first_misplaced_literal() {
    let quotes = "\"".repeat(LONG);
    for syntax in BOTH {
        assert_eq!(kind(&quotes, syntax), Some(ParseErrorKind::InvalidPosition));
    }
    let object = format!("_:a <http://e.x/p> {quotes}");
    assert_eq!(kind(&object, Syntax::NQuads), Some(ParseErrorKind::InvalidPosition));
    assert_eq!(kind(&object, Syntax::NTriples), Some(ParseErrorKind::GraphName));
}

#[test]
fn a_file_that_ends_anywhere_is_read_up_to_there() {
    for syntax in BOTH {
        for end in (0..=RICH.len()).filter(|end| RICH.is_char_boundary(*end)) {
            let text = RICH.get(..end).unwrap();
            let mut dictionary = Dictionary::new();
            let mut read = 0;
            let mut error = None;
            for statement in Options::new().syntax(syntax).statements(text, &mut dictionary) {
                match statement {
                    Ok(_) => read += 1,
                    Err(refused) => error = Some(refused),
                }
            }
            assert_eq!(read, text.matches(" .").count(), "{text}");
            let rest = text.rsplit_once(" .").map_or(text, |(_, rest)| rest);
            let is_complete = rest.trim().is_empty() || rest.trim().starts_with('#');
            assert_eq!(error.is_none(), is_complete, "{text}");
            if let Some(error) = error {
                assert!(text.get(error.span()).is_some());
                assert_eq!(error.line(), text.matches('\n').count() + 1);
            }
        }
    }
}

/// Pieces that valid and broken statements are made of.
const PIECES: [&str; 32] = [
    " ",
    "\t",
    "\n",
    "\r",
    ".",
    "#",
    "<",
    ">",
    "\"",
    "\\",
    "_",
    ":",
    "@",
    "^",
    "^^",
    "-",
    "--ltr",
    "<<(",
    ")>>",
    "VERSION",
    "_:a",
    "_:b.",
    "<http://e.x/p>",
    "<p>",
    "\"o\"",
    "\"o\"@en",
    "\"o\"^^<http://e.x/d>",
    "\\u00",
    "\\U0010FFFF",
    "\u{e9}",
    "\u{1F600}",
    "\0",
];

proptest! {
    #![proptest_config(ProptestConfig { cases: if cfg!(miri) { 4 } else { 256 }, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn no_text_makes_the_reader_panic(text in any::<String>()) {
        for syntax in BOTH {
            if let Err(error) = parse(&text, syntax) {
                prop_assert!(text.get(error.span()).is_some());
            }
        }
    }

    #[test]
    fn no_row_of_tokens_makes_the_reader_panic(pieces in vec(select(&PIECES), 0..24)) {
        let text = pieces.concat();
        for syntax in BOTH {
            if let Err(error) = parse(&text, syntax) {
                prop_assert!(text.get(error.span()).is_some());
                prop_assert!(!error.to_string().is_empty());
            }
        }
    }

    #[test]
    fn a_text_of_n_triples_is_a_text_of_n_quads(pieces in vec(select(&PIECES), 0..24)) {
        let text = pieces.concat();
        if parse(&text, Syntax::NTriples).is_ok() {
            prop_assert!(parse(&text, Syntax::NQuads).is_ok());
        }
    }
}
