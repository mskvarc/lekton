//! Reading in parts gives what reading at once gives.

use crate::{
    Options,
    ParseErrorKind,
    Syntax,
    parts::{MOST_PARTS, PART_LENGTH, ReadPart, TEXT_LENGTH, comparison::Outcome, first_mistake::FirstMistake, join_parts, part_count, read_parts, split},
};
use core::{
    cell::Cell,
    sync::atomic::{AtomicUsize, Ordering},
};
use lekton_rdf::{BlankScope, Dictionary, Indexes};
use proptest::{
    collection::vec,
    prelude::{ProptestConfig, prop_assert_eq, proptest},
    sample::select,
};
use std::{
    boxed::Box,
    fmt::Write,
    format,
    panic::resume_unwind,
    string::String,
    thread::{available_parallelism, yield_now},
    thread_local,
    time::{Duration, Instant},
    vec::Vec,
};

thread_local! {
    /// The number of threads that the last joint reading on this thread had, this one included.
    pub(super) static THREADS: Cell<usize> = const { Cell::new(0) };
}

/// Reads a text of N-Quads in at most `count` parts, or in one piece for `None`.
fn read(text: &str, count: Option<usize>) -> Outcome {
    Outcome::of(text, Syntax::NQuads, count).unwrap()
}

/// Lines that share terms with one another, some with mistakes.
const LINES: [&str; 12] = [
    "_:a <http://e.x/p> _:b .",
    "_:b <http://e.x/p> _:c _:a .",
    "_:c <http://e.x/q> \"1\"^^<http://e.x/d> .",
    "<http://e.x/d> <http://e.x/q> \"1\"@en .",
    "<http://e.x/s> <http://e.x/p> \"1\" <http://e.x/g> .",
    "<http://e.x/before> <http://e.x/r> \"2\"@de .",
    "_:d <http://e.x/r> \"é\"@en .",
    "_:e <http://e.x/s> _:a .",
    "# a comment",
    "",
    "",
    "",
];

#[test]
fn a_short_text_is_read_in_one_part_and_a_large_one_with_the_threads_there_are() {
    assert_eq!((TEXT_LENGTH / PART_LENGTH, MOST_PARTS), (4, 8));
    for (length, threads, parts) in [
        (0, 16, 1),
        (TEXT_LENGTH - 1, usize::MAX, 1),
        (TEXT_LENGTH, 0, 1),
        (TEXT_LENGTH, 1, 1),
        (TEXT_LENGTH, 2, 2),
        (TEXT_LENGTH, usize::MAX, 4),
        (TEXT_LENGTH + PART_LENGTH, 16, 5),
        (usize::MAX, 3, 3),
        (usize::MAX, 100, 8),
        (usize::MAX, usize::MAX, 8),
    ] {
        assert_eq!(part_count(length, threads), parts, "{length} bytes with {threads} threads");
    }
}

#[test]
fn parts_end_behind_line_breaks_and_leave_nothing_out() {
    let text = "one\ntwo\r\nthree\rfour\n\nfive and a long line\nsix";
    for count in 1..=text.len() + 1 {
        let parts = split(text, count).unwrap();
        assert!(!parts.is_empty() && parts.len() <= count);
        let mut end = 0;
        for part in &parts {
            assert_eq!(part.position(), end);
            end += part.rest().len();
            assert!(end == text.len() || part.rest().ends_with(['\n', '\r']), "{count}");
        }
        assert_eq!(end, text.len());
    }
}

#[test]
fn a_large_text_is_read_with_as_many_threads_as_the_limit_allows() {
    let comment = format!("#{}\n", "-".repeat((1 << 16) - 2));
    let text = comment.repeat(if cfg!(miri) { 1 } else { TEXT_LENGTH >> 16 });
    let most = if cfg!(miri) { 0 } else { TEXT_LENGTH / PART_LENGTH };
    let processors = available_parallelism().map_or(1, usize::from);
    let options = Options::new().indexes(Indexes::MINIMAL);
    let limited = [0, 1, 2, 3, 4, usize::MAX].map(|limit| (options.clone().max_threads(limit), limit));
    // The default is no limit.
    for (options, limit) in limited.into_iter().chain([(options, usize::MAX)]) {
        // A reading that is never divided leaves the 0.
        THREADS.set(0);
        assert!(options.parse(&text).unwrap().dataset().is_empty());
        let expected = if limit < 2 { 0 } else { limit.min(most).min(processors) };
        assert_eq!(THREADS.get(), expected, "{limit}");
    }
}

#[test]
fn a_long_line_takes_the_parts_that_it_covers() {
    let text = format!("{}\n{}", "a".repeat(59), "b\n".repeat(30));
    let lengths = |count| -> Vec<usize> { split(&text, count).unwrap().iter().map(|part| part.rest().len()).collect() };
    assert_eq!(lengths(1), [120]);
    assert_eq!(lengths(2), [62, 58]);
    // The line ends where the third part would begin.
    assert_eq!(lengths(4), [60, 32, 28]);
    assert_eq!(lengths(8), [60, 16, 16, 14, 14]);
}

#[test]
fn a_text_without_line_breaks_is_one_part() {
    assert_eq!(split("a long line", 4).unwrap().len(), 1);
    assert_eq!(split("", 4).unwrap().len(), 1);
}

#[test]
fn a_large_text_is_read_as_a_small_one() {
    let mut text = String::new();
    let count = if cfg!(miri) { 40 } else { 2_000 };
    for number in 0..count {
        let label = number * 7 % 1_000;
        writeln!(
            text,
            "_:n{label} <http://e.x/p{}> \"{}\" <http://e.x/g{}> .",
            number % 5,
            number % 300,
            number % 3
        )
        .unwrap();
    }
    let whole = read(&text, None);
    for count in [1, 2, 3, 8] {
        assert_eq!(read(&text, Some(count)), whole);
    }
}

/// Four blocks of one comment and two statements, of which `broken` have a mistake in the last line. The blocks have the same
/// length, so a cut into four parts falls behind each comment but the first.
fn four_parts(broken: &[usize]) -> String {
    let block = |number| {
        let (dashes, last) = if broken.contains(&number) {
            (59, "_:a .")
        } else {
            (40, "_:c <http://e.x/p> _:a .")
        };
        format!("#{}\n_:p{number} <http://e.x/p> _:b .\n{last}\n", "-".repeat(dashes))
    };
    (0..4).map(block).collect()
}

/// Reads four parts, each behind the first with `read`, and gives the number of quads or the kind and the line of the mistake.
fn join_with(text: &str, read: impl Fn(&str, usize, &FirstMistake) -> Option<ReadPart> + Sync) -> Result<usize, (ParseErrorKind, usize)> {
    assert_eq!(split(text, 4).unwrap().len(), 4);
    let (mut dictionary, mut labels) = (Dictionary::new(), BlankScope::new());
    join_parts(text, Syntax::NQuads, 4, &mut dictionary, &mut labels, read)
        .map(|quads| quads.len())
        .map_err(|error| (error.kind(), error.line()))
}

#[test]
fn a_part_that_no_thread_could_read_is_read_in_place() {
    for (text, expected) in [
        (four_parts(&[]), Ok(8)),
        (four_parts(&[0]), Err((ParseErrorKind::UnexpectedToken, 3))),
        (four_parts(&[1, 2]), Err((ParseErrorKind::UnexpectedToken, 6))),
        (four_parts(&[3]), Err((ParseErrorKind::UnexpectedToken, 12))),
    ] {
        assert_eq!(join_with(&text, |_, _, _| None), expected);
        // This unwinds as a panic does, without a message on standard error.
        assert_eq!(join_with(&text, |_, _, _| resume_unwind(Box::new(()))), expected);
        for lost in 1..4 {
            let read = |text: &str, number, mistake: &FirstMistake| {
                if number == lost {
                    resume_unwind(Box::new(()));
                }
                ReadPart::new(text, Syntax::NQuads, number, mistake)
            };
            assert_eq!(join_with(&text, read), expected);
        }
    }
}

#[test]
fn a_mistake_stops_the_parts_behind_it() {
    for (broken, stopped) in [(0, 3), (1, 2), (2, 1), (3, 0)] {
        let seen = AtomicUsize::new(0);
        let expected = Err((ParseErrorKind::UnexpectedToken, 3 * broken + 3));
        let read = |text: &str, number: usize, mistake: &FirstMistake| {
            if number <= broken {
                // The mistake is found when the part is read in place, because this gives nothing for it.
                return ReadPart::new(text, Syntax::NQuads, number, &FirstMistake::new());
            }
            let deadline = Instant::now() + Duration::from_secs(60);
            while !mistake.is_before(number) {
                if Instant::now() > deadline {
                    return None;
                }
                yield_now();
            }
            seen.fetch_add(1, Ordering::Relaxed);
            None
        };
        assert_eq!(join_with(&four_parts(&[broken]), read), expected);
        assert_eq!(seen.into_inner(), stopped);
    }
}

#[test]
fn a_part_is_given_up_behind_a_mistake_and_reports_its_own() {
    let good = "_:a <http://e.x/p> _:b .";
    let mistake = FirstMistake::new();
    assert!(ReadPart::new(good, Syntax::NQuads, 3, &mistake).is_some());
    assert!(!mistake.is_before(usize::MAX));

    assert!(ReadPart::new("_:a .", Syntax::NQuads, 2, &mistake).is_none());
    assert!(mistake.is_before(3) && !mistake.is_before(2));
    assert!(ReadPart::new(good, Syntax::NQuads, 3, &mistake).is_none());
    assert!(ReadPart::new(good, Syntax::NQuads, 1, &mistake).is_some());

    mistake.found_in(5);
    assert!(mistake.is_before(3) && !mistake.is_before(2));
}

#[test]
fn a_part_that_fits_is_moved_and_not_read_again() {
    let (mut dictionary, mut labels) = (Dictionary::new(), BlankScope::new());
    dictionary.blank(&mut labels, "b").unwrap();
    let part = ReadPart::new("_:a <http://e.x/p> _:b .", Syntax::NQuads, 1, &FirstMistake::new()).unwrap();
    let quads = part.join(&mut dictionary, &mut labels).unwrap();
    let ends: Vec<_> = quads.iter().map(|quad| (Some(quad.subject()), Some(quad.object()))).collect();
    assert_eq!(ends, [(labels.get("a"), labels.get("b"))]);
}

#[test]
fn a_part_that_does_not_fit_into_the_dictionary_is_read_in_place() {
    let (mut other, mut foreign) = (Dictionary::new(), BlankScope::new());
    other.blank(&mut foreign, "a").unwrap();
    let iris = "<http://e.x/s> <http://e.x/p> <http://e.x/o> .\n".repeat(4);
    // A scope of another dictionary is refused by joining a part, and by reading only where a blank node comes.
    for (text, expected) in [
        (iris.clone(), Ok(4)),
        (format!("{iris}<http://e.x/s> <http://e.x/p> _:b ."), Err((ParseErrorKind::UnknownTerm, 5))),
    ] {
        let read = read_parts(&text, Syntax::NQuads, 4, &mut Dictionary::new(), &mut foreign.clone());
        let read = read.map(|quads| quads.len()).map_err(|error| (error.kind(), error.line()));
        assert_eq!(read, expected);
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: if cfg!(miri) { 6 } else { 256 }, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn parts_give_the_terms_labels_and_mistakes_of_the_whole(
        lines in vec(select(&LINES), 0..40),
        mistake in select(&["", "", "_:f <http://e.x/new> .", "_:f <http://e.x/new> _:g . _:a", "_:a \"x\" _:b ."]),
        at in 0_usize..40,
        line_break in select(&["\n", "\r\n", "\r"]),
        count in 1_usize..9,
    ) {
        let mut lines = lines;
        lines.insert(at.min(lines.len()), mistake);
        let text = lines.join(line_break);
        prop_assert_eq!(read(&text, Some(count)), read(&text, None));
    }
}
