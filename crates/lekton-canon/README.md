# `lekton-canon`

`lekton-canon` writes the canonical form of an RDF dataset by RDFC-1.0, and hashes it with SHA-256, SHA-384 or SHA-512. The blank nodes get labels such as `_:c14n0`, which depend only on the data. Datasets that say the same then have the same text and the same hash.

It is a part of [`lekton`](https://crates.io/crates/lekton), for libraries that hash or sign RDF and don't read text. Applications should use `lekton`.

<p>
  <a href="https://crates.io/crates/lekton-canon"><img alt="latest version on crates.io" src="https://img.shields.io/crates/v/lekton-canon?style=plastic&amp;labelColor=14284c&amp;label=crates.io&amp;color=005fb9"></a>
  <a href="https://docs.rs/lekton-canon"><img alt="documentation on docs.rs" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=docs&amp;message=docs.rs&amp;color=005fb9"></a>
  <a href="#licence"><img alt="licence" src="https://img.shields.io/crates/l/lekton-canon?style=plastic&amp;labelColor=14284c&amp;label=licence&amp;color=1f7a37"></a>
  <a href="#stability"><img alt="oldest supported rust version" src="https://img.shields.io/crates/msrv/lekton-canon?style=plastic&amp;labelColor=14284c&amp;label=rust&amp;color=b45309"></a>
  <a href="#features"><img alt="supports no_std + alloc" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=supports&amp;message=no_std+%2B+alloc&amp;color=b45309"></a>
  <br>
  <a href="https://github.com/mskvarc/lekton/actions/workflows/tests.yaml?query=branch%3Amain"><img alt="tests" src="https://img.shields.io/github/actions/workflow/status/mskvarc/lekton/tests.yaml?style=plastic&amp;labelColor=14284c&amp;branch=main&amp;event=push&amp;label=tests"></a>
  <a href="https://www.w3.org/TR/rdf-canon/"><img alt="implements rdfc 1.0" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=rdfc&amp;message=1.0&amp;color=6f42c1"></a>
</p>

## Getting started

```bash
cargo add lekton-canon lekton-nquads
```

`canonicalize` takes a `Document` of [`lekton-rdf`](https://crates.io/crates/lekton-rdf). The parser is only here for the example.

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Two programs export the same offer with different labels.
    let first = "_:offer <https://schema.org/price> \"19.90\" .";
    let second = "_:b0 <https://schema.org/price> \"19.90\" .";

    let first = lekton_canon::canonicalize(&lekton_nquads::parse(first)?)?;
    let second = lekton_canon::canonicalize(&lekton_nquads::parse(second)?)?;
    assert_eq!(first.hash(), second.hash());
    assert_eq!(
        first.as_str(),
        "_:c14n0 <https://schema.org/price> \"19.90\" .\n"
    );
    Ok(())
}
```

Somebody can make a small dataset that takes years to canonicalise, so `canonicalize` returns an error when a budget runs out. Long lists in your own data can need a higher budget. The [documentation](https://docs.rs/lekton-canon) says which data does, and how to set it.

## Features

`lekton-canon` has one feature, `std`, which is on by default. It gives the hash tables of `lekton-rdf` random seeds. Without it, `lekton-canon` only needs an allocator.

## Stability

`lekton-canon` follows [Semantic Versioning](https://semver.org) and has the same version as the other crates of `lekton`. It needs Rust 1.89.0 or later, and I only raise that in a minor release.

You can store a canonical form or its hash, because later releases give you the same one. The exceptions are a bug in `lekton-canon` and a correction of RDFC-1.0 by the W3C, and the changelog says so when that happens.

A minor release can add kinds of errors, and an error that you get today can then have one of the new kinds. Any release can change the default budget and the number of steps that a dataset needs.

## Licence

Licensed under either of the [Apache License, Version 2.0](https://github.com/mskvarc/lekton/blob/main/LICENSE-APACHE.md) or the [MIT licence](https://github.com/mskvarc/lekton/blob/main/LICENSE-MIT.md), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
