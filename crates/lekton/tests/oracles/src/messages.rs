//! The parts of a large file that are datasets of their own.

use std::iter;

/// The line between two messages of a stream.
const BORDER: &str = "MESSAGE\n";

/// The text of the messages of a stream, whose first line tells its version and whose messages have a line between them. A text
/// without such lines is one message.
pub fn messages(text: &str) -> impl Iterator<Item = &str> {
    let text = match text.split_once('\n') {
        Some((first, rest)) if first.starts_with("VERSION ") => rest,
        Some(_) | None => text,
    };
    text.split(BORDER).filter(|message| !message.is_empty())
}

/// The lines about one page, for a text in which the graph name of each statement is the address of its page and the statements of
/// a page follow each other.
pub fn pages(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    iter::from_fn(move || {
        let page = address(rest.lines().next()?);
        let length = rest.split_inclusive('\n').take_while(|line| address(line) == page).map(str::len).sum();
        let (lines, after) = rest.split_at_checked(length)?;
        rest = after;
        Some(lines)
    })
}

/// The last term of a line.
fn address(line: &str) -> Option<&str> {
    let (_, address) = line.trim_end().trim_end_matches(['.', ' ']).rsplit_once(' ')?;
    Some(address)
}

#[cfg(test)]
mod tests {
    use crate::messages::{messages, pages};

    #[test]
    fn messages_are_what_stands_between_the_borders() {
        let read = |text| messages(text).collect::<Vec<_>>();
        assert_eq!(
            read("VERSION \"1.1-messages\"\n_:a <b:c> _:d .\nMESSAGE\n_:e <b:c> _:f .\n"),
            ["_:a <b:c> _:d .\n", "_:e <b:c> _:f .\n"]
        );
        assert_eq!(read("_:a <b:c> _:d ."), ["_:a <b:c> _:d ."]);
        assert_eq!(read(""), Vec::<&str>::new());
    }

    #[test]
    fn a_page_is_a_run_of_lines_with_one_graph_name() {
        let text = "_:a <b:c> \"x y\" <p:1> .\n_:a <b:d> _:e <p:1>   .\n_:a <b:c> _:d <p:2> .\n_:a <b:c> _:d <p:1> .";
        let read: Vec<usize> = pages(text).map(|page| page.lines().count()).collect();
        assert_eq!(read, [2, 1, 1]);
        assert_eq!(pages(text).collect::<String>(), text);
    }
}
