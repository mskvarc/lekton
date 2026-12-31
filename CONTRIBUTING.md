# Contributing to lekton

Thank you for helping improve `lekton`. This guide explains how to report a problem, set up the project and get a change merged.

By taking part you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md). To report a security issue, follow the [security policy](SECURITY.md) and do not open a public issue.

## Project Principles

Every review comes back to these, so read them before you write code.

- The crates implement RDF 1.1 as RDF 1.1 Concepts, RDF 1.1 N-Triples, RDF 1.1 N-Quads and RDF Dataset Canonicalization (RDFC-1.0) define it. A change to behaviour cites the section that justifies it.
- Every public item is a SemVer commitment, and the API has to stay 1.x. The one exception is `lekton-scan`, which is a part of `lekton`, shares its version and has no API promise of its own.
- `const` on a public function is such a commitment too. The methods of `Document`, `Dataset`, `Dictionary` and `BlankScope` are not `const`, so the way they store their data can change.
- Every syntax rule of the line formats lives in `lekton-nquads`, and the blank node label rule in `lekton-scan`.
- Canonicalization and isomorphism each have a plain counterpart in their tests, which is short, slow and has none of the shortcuts. Random datasets go through both. A new shortcut needs a test with a dataset that cannot do without it.
- The crates have no panic a caller can reach, no recursion whose depth depends on the input and no global state. Only `lekton-scan` holds `unsafe` code. Every published crate is `no_std`.
- Every scanning kernel for a vector unit has a portable equivalent, which `--cfg lekton_scalar` selects for a whole build, and is tested against a scalar reference.

## Reporting a Bug

Open an issue with:

- the crate, its version and the Cargo features you enabled
- the target, and any `RUSTFLAGS`, since the scanning kernels differ by target
- a minimal code sample that reproduces the problem
- what you expected and what happened
- if the crate disagrees with a standard, the section and the text that says so

If another library reads a document differently, check the standard first. The crate follows the standard, not other implementations.

## Proposing a Change

Open a pull request directly for a bug fix or a documentation fix.

Open an issue first for new functionality, a new public item, a new dependency or a breaking change, so the design is agreed before the code is written.

## Setting Up

The stable toolchain is pinned in `rust-toolchain.toml`, and `rustup` installs it on first use. Formatting, the docs.rs build of the docs, Miri and the fuzz targets run on the nightly that `fuzz/rust-toolchain.toml` pins, because `rustfmt.toml` uses unstable options and docs.rs builds with `--cfg docsrs`. The MSRV check needs Rust 1.89.0, the `rust-version` in `Cargo.toml`, and the `no_std` check needs the `thumbv7em-none-eabihf` target. The other checks need the tools on the last line.

```sh
rustup toolchain install nightly-2026-09-25 --profile minimal --component rustfmt,clippy,miri,rust-src
rustup toolchain install 1.89.0 --profile minimal
rustup target add thumbv7em-none-eabihf
cargo install --locked taplo-cli cargo-deny cargo-hack cargo-machete cargo-semver-checks cargo-fuzz
```

A newer nightly is a change of its own. It changes the channel of `fuzz/rust-toolchain.toml`, `NIGHTLY` in every workflow that names it and the commands in this guide.

## Before You Open a Pull Request

Each check below runs in CI and must pass with no warnings. `<published>` stands for `--package` of each of the five published crates.

| Check | Command |
| --- | --- |
| Format | `cargo +nightly-2026-09-25 fmt --check`, and again with `--manifest-path fuzz/Cargo.toml` for the fuzz workspace. Never with `--all`, which also formats path dependencies |
| TOML format | `taplo fmt --check` |
| Clippy | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` |
| Clippy per feature | `cargo hack --workspace --exclude lekton-oracles --exclude lekton-vocab-generator --each-feature clippy --all-targets --locked -- -D warnings` |
| Clippy per build | `cargo clippy --package lekton-nquads --package lekton-scan --lib --tests --all-features --locked -- -D warnings` under `RUSTFLAGS="--cfg lekton_scalar"`, and without `--tests` under `RUSTFLAGS="--cfg lekton_fuzzing"` |
| MSRV | `cargo +1.89.0 check --workspace --all-features --locked`, and `cargo +1.89.0 check <published> --no-default-features --locked` |
| Fuzz targets | `RUSTFLAGS="--cfg lekton_fuzzing" cargo +nightly-2026-09-25 clippy --manifest-path fuzz/Cargo.toml --all-targets --locked -- -D warnings`, under a copy of the workspace lints |
| `no_std` | `cargo check <published> --target thumbv7em-none-eabihf --no-default-features --locked` |
| Tests | `cargo test --workspace --all-features --locked`, and `cargo test <published> --no-default-features --locked` |
| Corpus | `LEKTON_CORPUS=<directory> cargo test --release --package lekton --package lekton-oracles --locked`, after `LEKTON_CORPUS=<directory> bash crates/lekton/tests/corpus/fetch.sh` |
| Miri | `MIRIFLAGS=-Zmiri-disable-isolation cargo +nightly-2026-09-25 miri test --package lekton-scan --all-features --locked`, and with `--lib` for `lekton-nquads` and `lekton-rdf` |
| Rustdoc | `RUSTDOCFLAGS="-D warnings --cfg docsrs" cargo +nightly-2026-09-25 doc --workspace --no-deps --document-private-items --all-features --locked -Zunstable-options -Zrustdoc-scrape-examples`, and again with `--no-default-features` in place of `--workspace`, `--all-features` and the `-Z` flags. Then, with the same flags, `cargo +nightly-2026-09-25 hack --workspace --exclude lekton-oracles --exclude lekton-vocab-generator --each-feature doc --no-deps --locked` |
| Feature powerset | `cargo hack --workspace --exclude lekton-oracles --exclude lekton-vocab-generator --feature-powerset --no-dev-deps check` |
| SemVer | `cargo semver-checks check-release --workspace --exclude lekton-scan --all-features`, which compares each crate that has an API promise with its newest release on crates.io |
| Licences, advisories, bans and sources | `cargo deny check` |
| Unused dependencies | `cargo machete --with-metadata` |

CI also runs the tests on AArch64, macOS and Windows, on i686 and big-endian s390x and with the portable back end, the corpus, and each fuzz target for two minutes.

The lint levels in `Cargo.toml`, `fuzz/Cargo.toml`, `clippy.toml`, `rustfmt.toml`, `.taplo.toml` and `deny.toml` are project policy. Fix the code, not the lint. Do not lower a level or add `#[allow(...)]` or `#[expect(...)]`. If you think a lint is wrong for one specific case, say why in the pull request.

## Tests

- Every module has tests, builders included.
- Every behaviour a standard defines is tested against that standard's own examples where it gives them, with the section cited.
- Every rejection the library promises has a test that matches on the error kind.
- The W3C suites and the isomorphism pairs live in `crates/lekton/tests/suites`, where [sources.md](crates/lekton/tests/suites/sources.md) says where each comes from and under which licence. To update one, copy the new files over the old ones without editing them, then change the commit in `sources.md` and the counts in the tests. A change to behaviour that a suite covers keeps that suite passing, invalid files included.
- A text is read by three readers that have to agree, which are `lekton-nquads`, the grammar of the standard and another parser. `crates/lekton/tests/oracles` is an unpublished package with what the tests and a fuzz target compare with. Its `src/grammar.rs` reads the grammar from the productions that the standard prints, and it is slow and shares no code with a parser. `crates/lekton/tests/altered_texts.rs` makes texts in order, which are every small change to a few lines, every short sequence of tokens and every character in every place, and a release build goes further than a debug build.
- `crates/lekton/tests/small_datasets.rs` compares and canonicalizes every dataset of a few statements, and holds the answers to a look at every order of the nodes and to published numbers of graphs.
- Large files are not in the repository. `crates/lekton/tests/corpus/fetch.sh` downloads about 140 MB of real data, test files of other libraries and hard graphs into the directory that `LEKTON_CORPUS` names, and [sources.md](crates/lekton/tests/corpus/sources.md) says what they are. Without the variable, a test that needs them says so and passes.
- `bash crates/lekton/tests/oracles/languages/make-hashes.sh` makes the canonical hashes in `suites/canonical-hashes` again, with implementations of RDFC-1.0 in three other languages.
- Where a standard leaves a reading open, the reading the code takes is in the README under Standards.
- The fuzz targets live in `fuzz/`, a cargo workspace of its own that builds on nightly. Run one with `mkdir -p fuzz/corpus/<target>` and `RUSTFLAGS="--cfg lekton_fuzzing" cargo +nightly-2026-09-25 fuzz run <target> fuzz/corpus/<target> crates/lekton/tests/suites -- -dict=fuzz/lines.dict -max_len=4096`, which starts from the files of the suites, and list them with `cargo fuzz list`. A change to a scanner, the reader, isomorphism or canonicalization runs the targets it reaches for a few minutes.
- The benchmarks are `cargo bench -p lekton-rdf --bench speed`, `cargo bench -p lekton-nquads --bench parsing` and `cargo bench -p lekton-canon --bench canonicalizing`. A change meant to make something faster shows a benchmark before and after it.

## Dependencies

- Before writing new functionality, look for a well-maintained crate that already does it.
- Every downstream build pays for a dependency. Prefer small dependency trees, and put a heavy dependency behind a Cargo feature. When a dependency's default features pull in something the crate doesn't use, or `std`, set `default-features = false` and list only the features it needs. No proc-macro crate goes under `lekton-rdf`.
- Declare full versions (`1.2.3`, never `1` or `1.2`) and no range operators. Keep every dependency table in alphabetical order.
- All crates share the version of `[workspace.package]` and are released together, each with the exact version of the others (`=1.0.0` in `[workspace.dependencies]`). A new version changes `[workspace.package]` and the four pins in one commit.
- Name a feature in kebab-case after what it enables, and enable optional dependencies with `dep:`.
- `Cargo.lock` and `fuzz/Cargo.lock` are committed, and CI builds with `--locked`.

## Commits

Commit messages follow [Conventional Commits](https://www.conventionalcommits.org), written in lowercase. The types are `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `style`, `build`, `ci` and `chore`. Mark a breaking change with `!`, as in `feat(rdf)!: rename the canonical writer`.

The changelog is generated from commit messages with `git-cliff`, and a commit that does not follow the format is left out of it.

## Pull Requests

- Keep a pull request to one concern.
- A change to an API updates every caller in the same pull request, and nothing is kept around for compatibility.

## Licence

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed under the [Apache License, Version 2.0](LICENSE-APACHE.md) and the [MIT licence](LICENSE-MIT.md), without any additional terms or conditions.
