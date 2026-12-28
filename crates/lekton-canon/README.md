<h1 align="center">lekton-canon</h1>

<p align="center">
  <strong>RDF Dataset Canonicalization for Rust.</strong><br>
  Label blank nodes with RDFC-1.0, write canonical N-Quads and hash them with SHA-256, SHA-384 or SHA-512, to sign, compare and deduplicate linked data. A budget stops dataset poisoning, and it is <code>no_std</code>.
</p>

<p align="center">
  <a href="#overview">Overview</a> ·
  <a href="#usage">Usage</a> ·
  <a href="#licence">Licence</a>
</p>

<p align="center">
  <a href="https://crates.io/crates/lekton-canon"><img alt="crates.io" src="https://img.shields.io/crates/v/lekton-canon"></a>
  <a href="https://docs.rs/lekton-canon"><img alt="docs.rs" src="https://img.shields.io/docsrs/lekton-canon"></a>
  <a href="#licence"><img alt="licence: MIT OR Apache-2.0" src="https://img.shields.io/badge/licence-MIT%20OR%20Apache--2.0-blue"></a>
  <img alt="msrv: 1.89" src="https://img.shields.io/badge/msrv-1.89-orange">
</p>

<p align="center">
  <a href="https://github.com/mskvarc/lekton/actions/workflows/tests.yaml"><img alt="tests" src="https://github.com/mskvarc/lekton/actions/workflows/tests.yaml/badge.svg"></a>
  <a href="https://github.com/mskvarc/lekton/actions/workflows/clippy.yaml"><img alt="clippy" src="https://github.com/mskvarc/lekton/actions/workflows/clippy.yaml/badge.svg"></a>
  <a href="https://github.com/mskvarc/lekton/actions/workflows/miri.yaml"><img alt="miri" src="https://github.com/mskvarc/lekton/actions/workflows/miri.yaml/badge.svg"></a>
  <a href="https://github.com/mskvarc/lekton/actions/workflows/deny.yaml"><img alt="deny" src="https://github.com/mskvarc/lekton/actions/workflows/deny.yaml/badge.svg"></a>
</p>

---

## Overview

Implements the W3C Recommendation RDF Dataset Canonicalization (RDFC-1.0), which labels the blank nodes of a dataset by its content alone, so that the text of two datasets can be compared, hashed or signed. It supports SHA-256, SHA-384 and SHA-512. It does not recurse, so the depth of the input cannot overflow the stack, and a budget ends the work on datasets that are made to take long. Lists with more than about a thousand blank nodes can need a higher budget than the default, as the crate docs explain.

Datasets with the same canonical text are isomorphic, and `lekton-canon` gives isomorphic datasets the same text if the budget suffices for both. RDFC-1.0 allows more than one text for a few datasets with named graphs, so another implementation can give another one there. The crate docs say more.

## Usage

```sh
cargo add lekton-canon lekton-nquads
```

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let document = lekton_nquads::parse("_:someone <http://xmlns.com/foaf/0.1/name> \"Alice\" .")?;
    let canonical = lekton_canon::canonicalize(&document)?;
    println!("{}", canonical.hash());
    Ok(())
}
```

## Licence

Licensed under either of the [Apache License, Version 2.0](https://github.com/mskvarc/lekton/blob/main/LICENSE-APACHE.md) or the [MIT licence](https://github.com/mskvarc/lekton/blob/main/LICENSE-MIT.md), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
