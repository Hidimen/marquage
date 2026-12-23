//! The value model produced by the parser and consumed by generators.
mod convert;
mod index;
mod map;
mod value;

pub use index::Index;
pub use map::Map;
pub use value::Value;

/// A type that can be built from a [`Value`].
///
/// Implemented for primitives and standard containers; use `#[derive(Parse)]`
/// from the `marquage` facade crate for your own structs and enums.
pub trait Parseable: Sized {
  /// Convert a value into `Self`.
  fn parse(v: Value) -> Result<Self, crate::error::CastError>;
}

/// A type that can be converted into a [`Value`].
///
/// Implemented for primitives and standard containers; use
/// `#[derive(Generate)]` from the `marquage` facade crate for your own types.
pub trait Generable {
  /// Convert `self` into a value.
  fn generate(self) -> Value;
  /// Convert a reference into a value.
  fn generate_ref(&self) -> Value;
}
