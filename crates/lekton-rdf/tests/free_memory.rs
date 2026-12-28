//! The memory that a dataset gives back, counted by the allocator.

use allocation_counter::measure;
use lekton_rdf::{Dataset, Document, Indexes, Triple, vocab::rdf};

/// The bytes that a call gives back beyond what it takes.
fn freed(run: impl FnOnce()) -> i64 {
    -measure(run).bytes_current
}

#[test]
fn packing_gives_back_the_room_between_quads_that_were_added_one_at_a_time() -> anyhow::Result<()> {
    let mut document = Document::new();
    let nodes = (0..5_000).map(|_| document.fresh_blank()).collect::<Result<Vec<_>, _>>()?;
    for indexes in [Indexes::MINIMAL, Indexes::ALL] {
        let mut dataset = Dataset::with_indexes(indexes);
        for (from, to) in nodes.iter().zip(nodes.iter().rev()) {
            dataset.insert(Triple::new(*from, rdf::REST, *to)?);
        }
        let given_back = freed(|| dataset.shrink_to_fit());
        assert!(given_back > 0, "{given_back}");
        // Nothing is left to give back.
        assert_eq!(freed(|| dataset.shrink_to_fit()), 0);
        let rest = freed(|| drop(dataset));
        assert!(given_back > rest / 10, "{given_back} of {rest}");
    }
    Ok(())
}

#[test]
fn a_document_gives_back_the_room_of_its_dataset_too() -> anyhow::Result<()> {
    let mut document = Document::new();
    for _ in 0..5_000 {
        let (from, to) = (document.fresh_blank()?, document.fresh_blank()?);
        document.insert(Triple::new(to, rdf::REST, from)?)?;
    }
    document.shrink_to_fit();
    let mut dataset = document.take_dataset();
    assert_eq!(freed(|| dataset.shrink_to_fit()), 0);
    Ok(())
}
