//! Texts made in order, read by `lekton`, by the grammar and by another parser. They are every small change to a few lines, every
//! short sequence of tokens in every place of a statement, and every character in every place of a term.
//!
//! A build with optimizations makes more of them than one without.

use anyhow::Context;
use lekton_oracles::{grammar::Format, parallel, readers::Readers};

/// Lines that have every terminal of the grammar and every escape between them.
const LINES: [&str; 12] = [
    "<http://e.x/s><http://e.x/p>_:a.b-c.",
    "_:a <http://e.x/p>\t\"a\\tb\" <http://e.x/g> . # c",
    "<a:b> <a:b> \"x\"@en-gb _:g .\r\n",
    "<a:b> <a:b> \"\"^^<a:d> .\n_:0 <a:b> _:0 .",
    "<a:\\u00E9> <a:b> \"\\u00e9\\U0001F600\" .",
    "<http://[::1]:80/%20?q#f> <a:b> <a:b> .",
    "_:a <a:b> \"\u{E9}\u{1F600}\" .",
    "_:\u{E9}\u{B7} <a:\u{E9}> _:1.\u{E9} <a:\u{10000}>.",
    "<a:b> <a:b> \"'\\\\\\\"\\n\" .",
    "# c\n\n<a:b> <a:b> <a:b> . \n\t#\n",
    "<a:b> <a:b> \"1\"^^ <a:d> .",
    "<a:b> <a:b> \"o\" @de-1996-x-y .",
];

/// Characters outside of ASCII that the grammars treat in different ways, or that a reader could take for white space or for the
/// end of a line.
const OTHERS: [char; 14] = [
    '\u{85}',
    '\u{A0}',
    '\u{B7}',
    '\u{D7}',
    '\u{E9}',
    '\u{301}',
    '\u{37E}',
    '\u{2028}',
    '\u{203F}',
    '\u{E000}',
    '\u{FEFF}',
    '\u{FFFE}',
    '\u{1F600}',
    '\u{10FFFF}',
];

/// The characters that are put into a line. A build without optimizations takes only a part of ASCII.
fn characters() -> impl Iterator<Item = char> + Clone {
    let ascii = ('\0'..='\u{7F}').filter(|character| !cfg!(debug_assertions) || "\0\t\n\r \"#%'-.09:<>@AZ\\^_`agnuUx{|}~\u{7F}".contains(*character));
    ascii.chain(OTHERS)
}

/// Every text that comes from a line by taking a character out, by cutting the line, or by putting a character before another one
/// or in its place.
fn altered(line: &str) -> impl Iterator<Item = String> {
    let places = line
        .char_indices()
        .map(|(place, character)| (place, character.len_utf8()))
        .chain([(line.len(), 0)]);
    places.flat_map(move |(place, length)| {
        let (before, rest) = line.split_at(place);
        let after = rest.split_at(length).1;
        let single = [before.to_owned(), rest.to_owned(), format!("{before}{after}")];
        let added = characters().flat_map(move |character| [format!("{before}{character}{rest}"), format!("{before}{character}{after}")]);
        single.into_iter().chain(added)
    })
}

/// How many texts there were.
#[derive(Debug, Clone, Copy, Default)]
struct Count {
    /// The texts that are read.
    read: usize,
    /// All texts.
    all: usize,
}

/// Checks that all readers agree on the texts.
fn check(readers: &Readers, texts: impl Iterator<Item = String>) -> anyhow::Result<Count> {
    let mut count = Count::default();
    for text in texts {
        for format in Format::ALL {
            let verdict = readers.read(&text, format).with_context(|| format!("{format:?} {text:?}"))?;
            count.read += usize::from(verdict.is_ok());
            count.all += 1;
        }
    }
    Ok(count)
}

/// Runs a check for each item and adds up the counts.
fn sum<T: Sync>(items: &[T], check: impl Fn(&T) -> anyhow::Result<Count> + Sync) -> anyhow::Result<Count> {
    let mut sum = Count::default();
    for count in parallel::map(items, 8, check) {
        let count = count?;
        sum.read += count.read;
        sum.all += count.all;
    }
    Ok(sum)
}

#[test]
fn every_small_change_to_a_line_is_read_alike() -> anyhow::Result<()> {
    let readers = Readers::new()?;
    let Count { read, all } = sum(&LINES, |line| check(&readers, altered(line)))?;
    assert!(read > 5_000 && all > 40_000, "{read} of {all}");
    Ok(())
}

/// The beginnings of a text, one for each place in a statement.
const BEGINNINGS: [&str; 8] = [
    "",
    "<a:b> ",
    "<a:b><a:b>",
    "_:a <a:b> \"o\"",
    "<a:b> <a:b> _:b",
    "<a:b> <a:b> <a:b> <a:b>",
    "<a:b> <a:b> <a:b> .",
    "<a:b> <a:b> <a:b> .\n",
];

/// Whole tokens, parts of tokens and syntax of RDF 1.2.
const TOKENS: [&str; 24] = [
    " ",
    "\n",
    "#",
    ".",
    "<a:b>",
    "<a>",
    "<",
    ">",
    "_:a",
    "_:",
    "_:b.",
    "\"o\"",
    "\"",
    "\\",
    "\\u0041",
    "@en",
    "@",
    "-x",
    "--ltr",
    "^^",
    "^",
    "<<(",
    ")>>",
    "VERSION \"1.2\"",
];

/// Every sequence of at most `count` tokens after a beginning.
fn sequences(beginning: &str, count: usize) -> impl Iterator<Item = String> {
    let mut longest = vec![beginning.to_owned()];
    let mut all = longest.clone();
    for _ in 0..count {
        longest = longest.iter().flat_map(|text| TOKENS.map(|token| format!("{text}{token}"))).collect();
        all.extend_from_slice(&longest);
    }
    all.into_iter()
}

#[test]
fn every_short_sequence_of_tokens_is_read_alike() -> anyhow::Result<()> {
    let readers = Readers::new()?;
    let count = if cfg!(debug_assertions) { 2 } else { 4 };
    let Count { read, all } = sum(&BEGINNINGS, |beginning| check(&readers, sequences(beginning, count)))?;
    assert!(read > 200 && all > 9_000, "{read} of {all}");
    Ok(())
}

/// A text before and after a character, for every place in which a grammar has a set of characters.
const PLACES: [(&str, &str); 12] = [
    ("", "<a:b> <a:b> <a:b> ."),
    ("<a:b>", "<a:b> <a:b> ."),
    ("_:", " <a:b> <a:b> ."),
    ("_:a", "b <a:b> <a:b> ."),
    ("_:a", " <a:b> <a:b> ."),
    ("<a:b> <a:b> _:a.", " ."),
    ("<a:", "> <a:b> <a:b> ."),
    ("<a:b> <a:b> \"", "\" ."),
    ("<a:b> <a:b> \"\\", "0041\" ."),
    ("<a:b> <a:b> \"o\"@", "e ."),
    ("<a:b> <a:b> \"o\"@e", " ."),
    ("<a:b> <a:b> <a:b> . #", "\n"),
];

#[test]
fn every_character_is_read_alike_in_every_place() -> anyhow::Result<()> {
    let readers = Readers::new()?;
    let characters: Vec<char> = if cfg!(debug_assertions) {
        // The grammar treats all characters between two of these alike.
        readers.grammar(Format::NQuads).boundaries().into_iter().chain(OTHERS).collect()
    } else {
        ('\0'..=char::MAX).collect()
    };
    let Count { read, all } = sum(&PLACES, |(before, after)| {
        check(&readers, characters.iter().map(|character| format!("{before}{character}{after}")))
    })?;
    assert!(read > 500 && all > 2_000, "{read} of {all}");
    Ok(())
}
