//! Removes quads by pattern, then drops the terms that no quad uses any more.
//!
//! ```text
//! removed 2 quads
//! 7 terms before, 3 terms after
//! ```

use lekton::{nquads, rdf::Pattern};

/// A name and two mailboxes.
const TEXT: &str = r#"
<http://example.com/alice> <http://xmlns.com/foaf/0.1/name> "Alice" .
<http://example.com/alice> <http://xmlns.com/foaf/0.1/mbox> <mailto:alice@example.com> .
<http://example.com/bob> <http://xmlns.com/foaf/0.1/mbox> <mailto:bob@example.com> .
"#;

fn main() -> anyhow::Result<()> {
    let mut document = nquads::parse(TEXT)?;
    let Some(mailbox) = document.get_iri("http://xmlns.com/foaf/0.1/mbox") else {
        return Ok(());
    };

    let removed = document.remove_matching(Pattern::ANY.predicate(mailbox));
    println!("removed {removed} quads");

    // Ids such as `mailbox` belong to `document` and mean nothing in `compacted`. The second value converts them.
    let (compacted, _) = document.compact()?;
    println!("{} terms before, {} terms after", document.dictionary().len(), compacted.dictionary().len());
    Ok(())
}
