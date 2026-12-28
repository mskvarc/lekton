//! Lines and columns.

use lekton_scan::find_line_break;

/// A place in a text as an editor shows it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Place {
    /// The line, counted from 1. A line ends at LF, CR or CRLF.
    pub(crate) line: usize,
    /// The character in the line, counted from 1.
    pub(crate) column: usize,
}

impl Place {
    /// The place of the character that begins at `offset`.
    pub(crate) fn of(text: &str, offset: usize) -> Place {
        let mut line = 1;
        let mut line_start = 0;
        while let Some(length) = text.as_bytes().get(line_start..offset).and_then(find_line_break) {
            line_start += length;
            let break_length = if text.as_bytes().get(line_start..offset).is_some_and(|rest| rest.starts_with(b"\r\n")) {
                2
            } else {
                1
            };
            line_start += break_length;
            line += 1;
        }
        let before = text.get(line_start..offset).into_iter().flat_map(str::chars).count();
        Place { line, column: before + 1 }
    }
}

#[cfg(test)]
mod tests;
