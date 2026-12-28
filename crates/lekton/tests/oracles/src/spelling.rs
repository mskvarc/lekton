//! Random lines of N-Triples and N-Quads, spelled in every way that the grammar allows, and broken ones.

use proptest::{
    char::ranges,
    collection::vec,
    option,
    prelude::{Just, Strategy, any, prop_oneof},
    sample::select,
};

/// One character of a string or an IRI, written as itself or with a numeric escape.
fn spelled(characters: impl Strategy<Value = char>, needs_escape: fn(char) -> bool) -> impl Strategy<Value = String> {
    (characters, 0..3).prop_map(move |(character, spelling)| match spelling {
        0 if !needs_escape(character) => character.to_string(),
        1 if u32::from(character) <= 0xFFFF => format!("\\{}{:04X}", 'u', u32::from(character)),
        _ => format!("\\U{:08x}", u32::from(character)),
    })
}

/// An IRI between its brackets.
fn iri() -> impl Strategy<Value = String> {
    let character = prop_oneof![
        ranges(vec!['a'..='z', '0'..='9', '\u{A0}'..='\u{2FF}', '\u{10000}'..='\u{1FFFD}'].into()),
        select(&['/', '?', '-', '.'][..])
    ];
    vec(spelled(character, |_| false), 0..6).prop_map(|path| format!("<http://e.x/{}>", path.concat()))
}

/// A literal with its suffix.
fn literal() -> impl Strategy<Value = String> {
    let character = spelled(any::<char>(), |character| matches!(character, '"' | '\\' | '\n' | '\r'));
    let short = select(&["\\t", "\\b", "\\n", "\\r", "\\f", "\\\"", "\\'", "\\\\"][..]).prop_map(str::to_owned);
    let suffix = prop_oneof![
        select(&["", "@en", "@EN-gb", "@zh-Hant-TW", "@x-a-b"][..]).prop_map(str::to_owned),
        iri().prop_map(|datatype| format!("^^{datatype}"))
    ];
    (vec(prop_oneof![character, short], 0..8), suffix).prop_map(|(lexical, suffix)| format!("\"{}\"{suffix}", lexical.concat()))
}

/// A blank node.
fn blank() -> impl Strategy<Value = String> {
    select(&["_:a", "_:b0", "_:0", "_:a.b", "_:a..b", "_:_-", "_:\u{e9}\u{b7}", "_:z\u{301}"][..]).prop_map(str::to_owned)
}

/// A line with a triple, any blanks between its terms and any end.
pub fn triple() -> impl Strategy<Value = String> {
    line(Just(String::new()))
}

/// A line with a quad, whose graph can be the default graph.
pub fn quad() -> impl Strategy<Value = String> {
    // Two blank nodes side by side need a blank between them, because `_` belongs to the label.
    let name = prop_oneof![(blanks(), iri()), (select(&[" ", "\t"][..]), blank())];
    line(option::of(name).prop_map(|name| name.map(|(gap, name)| format!("{gap}{name}")).unwrap_or_default()))
}

/// The blanks between two terms, which can be none.
fn blanks() -> impl Strategy<Value = &'static str> {
    select(&["", " ", "\t", "  \t"][..])
}

/// A line whose object is followed by `graph`.
fn line(graph: impl Strategy<Value = String>) -> impl Strategy<Value = String> {
    let node = || prop_oneof![iri(), blank()];
    let end = select(&["\n", "\r", "\r\n", " \n", "# a comment\n", "\n\n", "\n # a comment\n"][..]);
    let object = prop_oneof![node(), literal()];
    let gaps = (blanks(), blanks(), blanks(), blanks());
    (node(), iri(), object, graph, gaps, end)
        .prop_map(|(subject, predicate, object, graph, gaps, end)| format!("{subject}{}{predicate}{}{object}{graph}{}.{}{end}", gaps.0, gaps.1, gaps.2, gaps.3))
}

/// Characters that begin or end a token, whole tokens, and broken ones.
const PIECES: [&str; 40] = [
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
    "VERSION \"1\"",
    "_:a",
    "_:b.",
    "_:-",
    "<http://e.x/p>",
    "<p>",
    "<a:b c>",
    "\"o\"",
    "\"o\"@en",
    "\"o\"@abcdefghij",
    "\"o\"@a-b-c",
    "\"o\"^^<http://e.x/d>",
    "\\t",
    "\\u00",
    "\\U0010FFFF",
    "\u{e9}",
    "\0",
    "'x'",
    "%zz",
    "%20",
    "\u{E000}",
    "[",
];

/// A line with three or four terms, in which some pieces are missing, exchanged or too many.
pub fn broken_line() -> impl Strategy<Value = String> {
    // Up to one piece is taken out and up to one put in its place.
    let edits = vec((0..9_usize, 0..2_usize, option::of(select(&PIECES[..]))), 0..4);
    let object = select(&["_:b", "<http://e.x/o>", "\"o\"", "\"o\"@en", "\"o\"^^<http://e.x/d>"][..]);
    let graph = select(&["", "_:g ", "<http://e.x/g> "][..]);
    (object, graph, edits).prop_map(|(object, graph, edits)| {
        let mut pieces = vec!["_:a", " ", "<http://e.x/p>", " ", object, " ", graph, ".", "\n"];
        for (place, removed, added) in edits {
            let start = place.min(pieces.len());
            let end = (start + removed).min(pieces.len());
            pieces.splice(start..end, added);
        }
        pieces.concat()
    })
}
