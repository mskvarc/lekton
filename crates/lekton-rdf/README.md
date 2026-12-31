# `lekton-rdf`

`lekton-rdf` holds RDF 1.1 datasets in memory. You can build, search, join, compare and write them. The output is N-Quads, or N-Triples if there are no named graphs, with lines such as `<http://example.org/lamp> <https://schema.org/name> "Desk lamp" .`

It is the part of [`lekton`](https://crates.io/crates/lekton) for libraries that take or return RDF and don't read text. Applications should use `lekton`, which also has the parser and the canonical form.

<p>
  <a href="https://crates.io/crates/lekton-rdf"><img alt="latest version on crates.io" src="https://img.shields.io/crates/v/lekton-rdf?style=plastic&amp;labelColor=14284c&amp;label=crates.io&amp;color=005fb9"></a>
  <a href="https://docs.rs/lekton-rdf"><img alt="documentation on docs.rs" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=docs&amp;message=docs.rs&amp;color=005fb9"></a>
  <a href="#licence"><img alt="licence" src="https://img.shields.io/crates/l/lekton-rdf?style=plastic&amp;labelColor=14284c&amp;label=licence&amp;color=1f7a37"></a>
  <a href="#stability"><img alt="oldest supported rust version" src="https://img.shields.io/crates/msrv/lekton-rdf?style=plastic&amp;labelColor=14284c&amp;label=rust&amp;color=b45309"></a>
  <a href="#features"><img alt="supports no_std + alloc" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=supports&amp;message=no_std+%2B+alloc&amp;color=b45309"></a>
  <br>
  <a href="https://github.com/mskvarc/lekton/actions/workflows/tests.yaml?query=branch%3Amain"><img alt="tests" src="https://img.shields.io/github/actions/workflow/status/mskvarc/lekton/tests.yaml?style=plastic&amp;labelColor=14284c&amp;branch=main&amp;event=push&amp;label=tests"></a>
  <a href="https://github.com/mskvarc/lekton/actions/workflows/miri.yaml?query=branch%3Amain"><img alt="miri" src="https://img.shields.io/github/actions/workflow/status/mskvarc/lekton/miri.yaml?style=plastic&amp;labelColor=14284c&amp;branch=main&amp;event=push&amp;label=miri"></a>
  <a href="https://www.w3.org/TR/rdf11-concepts/"><img alt="implements rdf 1.1" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=rdf&amp;message=1.1&amp;color=6f42c1"></a>
</p>

## Getting started

```bash
cargo add lekton-rdf
```

Add the terms first, and then the statements that use them. A `Pattern` picks some of the statements.

```rust
use lekton_rdf::{Document, Pattern, vocab};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut shop = Document::new();
    let product = shop.iri("https://schema.org/Product")?;
    for (id, name) in [("lamp", "Desk lamp"), ("chair", "Office chair")] {
        let id = shop.iri(&format!("http://example.org/{id}"))?;
        let name = shop.string(name)?;
        shop.add(id, vocab::rdf::TYPE, product)?;
        shop.add(id, vocab::rdfs::LABEL, name)?;
    }

    let is_product = Pattern::ANY.predicate(vocab::rdf::TYPE).object(product);
    for id in shop.subjects(is_product) {
        println!("{}", id.display(&shop));
    }
    assert_eq!(shop.subjects(is_product).count(), 2);
    Ok(())
}
```

The full API is on [docs.rs](https://docs.rs/lekton-rdf). The [README of `lekton`](https://github.com/mskvarc/lekton#readme) has examples for each task, and says which rules of RDF it follows.

## Features

`lekton-rdf` has one feature, `std`, which is on by default. It gives the hash tables random seeds. Without it, `lekton-rdf` only needs an allocator, and somebody who chooses the terms can slow down lookups.

## Stability

`lekton-rdf` follows [Semantic Versioning](https://semver.org) and has the same version as the other crates of `lekton`. It needs Rust 1.89.0 or later, and I only raise that in a minor release.

A release that fixes a departure from a standard can change which terms `lekton-rdf` accepts, or how it writes them. The changelog says so when that happens. IRIs are checked by [`iri-rs`](https://crates.io/crates/iri-rs) and language tags by [`endonym`](https://crates.io/crates/endonym), so an update of one of them can also change which ones are valid.

A minor release can add kinds of errors, and an error that you get today can then have one of the new kinds. In a `match`, only the constants in `vocab` are sure to keep working as patterns. Others, such as `Pattern::ANY`, can stop.

Any release can change the order of statements, the values of ids, the wording of an error message, the `Debug` output and the default budget.

## Licence

Licensed under either of the [Apache License, Version 2.0](https://github.com/mskvarc/lekton/blob/main/LICENSE-APACHE.md) or the [MIT licence](https://github.com/mskvarc/lekton/blob/main/LICENSE-MIT.md), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
