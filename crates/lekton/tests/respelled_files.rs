//! Every file of the suites, read by `lekton`, by the grammar and by another parser, and again after its statements were written in
//! other spellings.

use anyhow::Context;
use lekton_oracles::{
    grammar::Format,
    parallel,
    readers::{Readers, read_with_other_parser},
    respelling::Style,
    suite,
};
use std::fs;

/// The most bytes of a file that is respelled. The grammar is slow in a build without optimizations.
const LARGEST: usize = if cfg!(debug_assertions) { 1_000 } else { usize::MAX };

#[test]
fn every_file_of_the_suites_says_the_same_in_every_spelling() -> anyhow::Result<()> {
    let readers = Readers::new()?;
    let files = suite::line_files()?;
    let read = parallel::map(&files, 8, |file| {
        let check = || {
            let text = fs::read_to_string(file)?;
            let is_respelled = text.len() <= LARGEST;
            let mut read = 0;
            for format in Format::ALL {
                if !is_respelled {
                    read += usize::from(read_with_other_parser(&text, format)?.is_ok());
                    continue;
                }
                let Ok(count) = readers.read(&text, format)? else {
                    continue;
                };
                let grammar = readers.grammar(format);
                let statements = grammar.statements(&text)?;
                for style in Style::ALL {
                    let written = style.write(&statements).context("a text that is read has only characters")?;
                    anyhow::ensure!(readers.read(&written, format)? == Ok(count), "{style:?} is refused");
                    anyhow::ensure!(grammar.statements(&written)? == statements, "{style:?} gives other statements");
                }
                read += 1;
            }
            Ok(read)
        };
        check().with_context(|| file.display().to_string())
    });
    let read = read.into_iter().sum::<anyhow::Result<usize>>()?;
    assert!(files.len() > 1_400 && read > 2_000, "{} files gave {read} texts", files.len());
    Ok(())
}
