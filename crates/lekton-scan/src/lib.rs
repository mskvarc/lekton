//! The byte scanning kernels behind `lekton`.
//!
//! This crate is a part of `lekton` and has no API promise of its own. It shares the version of the other crates, and any
//! release can change or remove its functions. Depend on `lekton`.
//!
//! [`find_iri_stop`], [`find_string_stop`], [`find_line_break`] and [`find_escape_candidate`] return the index of the
//! first byte of a fixed set in a slice, or `None` when the slice holds none. They read no byte outside the slice. They
//! run on NEON on little-endian `aarch64`, on SSE2 or AVX2 on `x86_64` and on 64-bit words elsewhere, and the answer is
//! the same on every target.
//!
//! - Reading a line of N-Triples or N-Quads: [`find_iri_stop`], [`find_string_stop`] and [`find_line_break`].
//! - Writing a literal: [`find_escape_candidate`].
//! - Blank node labels, which reading and naming a blank node share: [`find_blank_node_label_end`].
//!
//! This is the only crate of the workspace that holds `unsafe` code.
#![no_std]
#[cfg(any(feature = "std", test))]
extern crate std;

mod byte_set;
#[cfg(any(test, lekton_fuzzing))]
mod comparison;
#[cfg(lekton_fuzzing)]
pub mod fuzzing;
mod kernel;
mod label;
mod stop;

pub use crate::{
    label::find_blank_node_label_end,
    stop::{find_escape_candidate, find_iri_stop, find_line_break, find_string_stop},
};
