//! The speed of the core, from adding terms to comparing datasets.

mod adding;
mod comparing;
mod graph_shapes;
mod loading;
mod pseudorandom;
mod random_dataset;
mod scanning;
mod small_document;
mod writing;

use criterion::Criterion;

/// Runs every benchmark that the command line selects.
fn main() -> anyhow::Result<()> {
    let mut criterion = Criterion::default().configure_from_args();
    adding::bench(&mut criterion)?;
    loading::bench(&mut criterion)?;
    scanning::bench(&mut criterion)?;
    comparing::bench(&mut criterion)?;
    writing::bench(&mut criterion)?;
    small_document::bench(&mut criterion)?;
    criterion.final_summary();
    Ok(())
}
