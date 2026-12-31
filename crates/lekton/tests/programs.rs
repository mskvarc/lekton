//! Every program under `examples/` runs, and its assertions hold.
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

/// Runs one program, which ends with an error if one of its assertions fails.
fn check(program: &Path) -> anyhow::Result<()> {
    let name = program.file_stem().and_then(OsStr::to_str).context("a program has no name")?;
    let output = Command::new(env!("CARGO"))
        .args(["run", "--quiet", "--locked", "--all-features", "--example", name])
        .output()?;
    ensure!(output.status.success(), "{name} failed: {}", String::from_utf8_lossy(&output.stderr));
    Ok(())
}

#[test]
fn the_assertions_of_every_program_hold() {
    let programs = programs().unwrap();
    for program in &programs {
        check(program).unwrap();
    }
    assert_eq!(programs.len(), 7);
}
