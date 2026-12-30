<h1 align="center">lekton-scan</h1>

<p align="center">
  <strong>The byte scanning kernels behind lekton.</strong><br>
  They find the end of an IRI, a string, a line or a blank node label with NEON, SSE2, AVX2 or plain 64-bit words, in <code>no_std</code> code that never allocates.
</p>

<p align="center">
  <a href="#overview">Overview</a> ·
  <a href="#usage">Usage</a> ·
  <a href="#licence">Licence</a>
</p>

<p align="center">
  <a href="https://crates.io/crates/lekton-scan"><img alt="crates.io" src="https://img.shields.io/crates/v/lekton-scan"></a>
  <a href="https://docs.rs/lekton-scan"><img alt="docs.rs" src="https://img.shields.io/docsrs/lekton-scan"></a>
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

Each kernel finds the next byte of a set in a slice, with a SIMD back end where the target has one and a scalar reference that it agrees with. It is the only crate of the project that holds `unsafe` code.

## Usage

This crate is a part of [lekton](https://crates.io/crates/lekton) and has no API promise of its own. It shares the version of the other crates, and any release can change or remove its functions. Depend on `lekton`.

```sh
cargo add lekton
```

## Licence

Licensed under either of the [Apache License, Version 2.0](https://github.com/mskvarc/lekton/blob/main/LICENSE-APACHE.md) or the [MIT licence](https://github.com/mskvarc/lekton/blob/main/LICENSE-MIT.md), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
