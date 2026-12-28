//! Every program under `examples/` runs and prints what its comment says.
#![cfg(all(feature = "canon", feature = "nquads"))]

use anyhow::{Context, ensure};
use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// The sources of the programs in the order of their names.
fn programs() -> anyhow::Result<Vec<PathBuf>> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples");
    let mut programs = fs::read_dir(folder)?.map(|entry| Ok(entry?.path())).collect::<anyhow::Result<Vec<_>>>()?;
    programs.sort_unstable();
    Ok(programs)
}

/// The lines of the output that the comment of a program shows.
fn promised(comment: &str) -> Vec<&str> {
    comment
        .lines()
        .filter_map(|line| line.strip_prefix("//! "))
        .skip_while(|line| *line != "```text")
        .skip(1)
        .take_while(|line| *line != "```")
        .collect()
}

/// What a program writes to standard output.
fn output(name: &str) -> anyhow::Result<String> {
    let output = Command::new(env!("CARGO"))
        .args(["run", "--quiet", "--locked", "--all-features", "--example", name])
        .output()?;
    ensure!(output.status.success(), "{name} failed: {}", String::from_utf8_lossy(&output.stderr));
    Ok(String::from_utf8(output.stdout)?)
}

/// Runs one program and compares its output with its comment.
fn check(program: &Path) -> anyhow::Result<()> {
    let name = program.file_stem().and_then(OsStr::to_str).context("a program has no name")?;
    let source = fs::read_to_string(program)?;
    let output = output(name)?;
    let (mut promised, mut printed) = (promised(&source), output.lines().collect::<Vec<_>>());
    ensure!(!promised.is_empty(), "the comment of {name} shows no output");
    if source.contains("is not specified") {
        promised.sort_unstable();
        printed.sort_unstable();
    }
    ensure!(printed == promised, "{name} printed {printed:#?} and its comment shows {promised:#?}");
    Ok(())
}

#[test]
fn every_program_prints_what_its_comment_says() {
    let programs = programs().unwrap();
    for program in &programs {
        check(program).unwrap();
    }
    assert_eq!(programs.len(), 13);
}
