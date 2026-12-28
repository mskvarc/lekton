//! Small random datasets that several fuzz targets share.

mod sample;
mod statement;

pub use crate::{
    sample::Sample,
    statement::{Statement, Term},
};
