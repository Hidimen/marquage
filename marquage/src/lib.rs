//! Marquage: parser, data model, generators, derive macros and error types.

mod api;
pub mod data;
pub mod error;
pub mod generate;
#[macro_use]
mod macros;
pub mod parse;

pub use api::{from_file, from_slice, from_slice_unchecked, from_str};
pub use data::{Generable, Map, Parseable};
#[cfg(feature = "derive")]
pub use marquage_derive::*;
