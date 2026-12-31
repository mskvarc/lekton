# `lekton-nquads`

`lekton-nquads` reads N-Quads and N-Triples. Each line of these formats has one statement of RDF 1.1, and `<http://example.org/lamp> <https://schema.org/name> "Desk lamp" .` is an example. An error has the line, the column and the range of bytes.

It is the parser of [`lekton`](https://crates.io/crates/lekton), for libraries that don't need the canonical form. Applications should use `lekton`.

<p>
  <a href="https://crates.io/crates/lekton-nquads"><img alt="latest version on crates.io" src="https://img.shields.io/crates/v/lekton-nquads?style=plastic&amp;labelColor=14284c&amp;label=crates.io&amp;color=005fb9"></a>
  <a href="https://docs.rs/lekton-nquads"><img alt="documentation on docs.rs" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=docs&amp;message=docs.rs&amp;color=005fb9"></a>
  <a href="#licence"><img alt="licence" src="https://img.shields.io/crates/l/lekton-nquads?style=plastic&amp;labelColor=14284c&amp;label=licence&amp;color=1f7a37"></a>
  <a href="#stability"><img alt="oldest supported rust version" src="https://img.shields.io/crates/msrv/lekton-nquads?style=plastic&amp;labelColor=14284c&amp;label=rust&amp;color=b45309"></a>
  <a href="#features"><img alt="supports no_std + alloc" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=supports&amp;message=no_std+%2B+alloc&amp;color=b45309"></a>
  <br>
  <a href="https://github.com/mskvarc/lekton/actions/workflows/tests.yaml?query=branch%3Amain"><img alt="tests" src="https://img.shields.io/github/actions/workflow/status/mskvarc/lekton/tests.yaml?style=plastic&amp;labelColor=14284c&amp;branch=main&amp;event=push&amp;label=tests"></a>
  <a href="https://github.com/mskvarc/lekton/actions/workflows/miri.yaml?query=branch%3Amain"><img alt="miri" src="https://img.shields.io/github/actions/workflow/status/mskvarc/lekton/miri.yaml?style=plastic&amp;labelColor=14284c&amp;branch=main&amp;event=push&amp;label=miri"></a>
  <a href="https://www.w3.org/TR/n-quads/"><img alt="implements n-quads 1.1" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=n-quads&amp;message=1.1&amp;color=6f42c1"></a>
  <a href="https://www.w3.org/TR/n-triples/"><img alt="implements n-triples 1.1" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=n-triples&amp;message=1.1&amp;color=6f42c1"></a>
</p>

## Getting started

```bash
cargo add lekton-nquads
```

`parse` returns a `Document` of [`lekton-rdf`](https://crates.io/crates/lekton-rdf). A document prints as N-Quads again.

```rust
const PRODUCTS: &str = r#"
<http://example.org/lamp> <https://schema.org/name> "Desk lamp" .
<http://example.org/lamp> <https://schema.org/offers> _:offer .
_:offer <https://schema.org/price> "19.90" .
"#;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let products = lekton_nquads::parse(PRODUCTS)?;
    assert_eq!(products.len(), 3);
    print!("{products}");

    // An IRI needs a scheme, such as `https:`.
    let error = lekton_nquads::parse("_:lamp <name> \"Lamp\" .").unwrap_err();
    assert_eq!((error.line(), error.column()), (1, 8));
    Ok(())
}
```

The full API is on [docs.rs](https://docs.rs/lekton-nquads). The [README of `lekton`](https://github.com/mskvarc/lekton#readme) shows how to read large files, and says where the parser is stricter than the grammar.

## Features

`lekton-nquads` has one feature, `std`, which is on by default. It gives the hash tables random seeds, and reads texts of 16&nbsp;MiB or more with several threads. Without it, `lekton-nquads` only needs an allocator, and somebody who chooses the terms can slow down lookups.

## Stability

`lekton-nquads` follows [Semantic Versioning](https://semver.org) and has the same version as the other crates of `lekton`. It needs Rust 1.89.0 or later, and I only raise that in a minor release.

A release that fixes a departure from a standard can change which texts `lekton-nquads` accepts. The changelog says so when that happens. IRIs are checked by [`iri-rs`](https://crates.io/crates/iri-rs) and language tags by [`endonym`](https://crates.io/crates/endonym), so an update of one of them can also change which ones are valid.

A minor release can add kinds of errors, and an error that you get today can then have one of the new kinds. Any release can change the wording of an error message and the bytes that it points to.

## Licence

Licensed under either of the [Apache License, Version 2.0](https://github.com/mskvarc/lekton/blob/main/LICENSE-APACHE.md) or the [MIT licence](https://github.com/mskvarc/lekton/blob/main/LICENSE-MIT.md), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
