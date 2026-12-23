//! Library error.
use std::{fmt::Display, io};

use crate::{builtin::BuiltinError, parse::error::ParserError};

/// Type casting error.
///
/// Usually happens when [Value](crate::data::Value) converts to Rust data structures.
#[derive(Debug)]
pub enum CastError {
  /// Types are mismatched.
  IncompatibleType,
  /// Needed field is not found in a map collection.
  FieldNotFound(String),
}

impl Display for CastError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      Self::IncompatibleType => write!(f, "Incompatible type"),
      Self::FieldNotFound(field) => write!(f, "Field {field} is not found"),
    }
  }
}
impl std::error::Error for CastError {}

/// General library error.
#[derive(Debug)]
pub enum Error {
  /// Representing [CastError].
  Cast(CastError),
  /// Representing [ParserError].
  Parse(ParserError),
  /// Representing [BuiltinError].
  Builtin(BuiltinError),
  /// A [u8] slice is an invalid UTF-8 string.
  InvalidSlice,
  /// Representing [std::io::Error].
  IOError(io::Error),
}

impl Display for Error {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      Self::Cast(c) => write!(f, "{c}"),
      Self::Parse(p) => write!(f, "{p}"),
      Self::Builtin(b) => write!(f, "{b}"),
      Self::InvalidSlice => write!(f, "Slice is not a valid UTF-8 dataset"),
      Self::IOError(e) => write!(f, "{e}"),
    }
  }
}

impl std::error::Error for Error {}

impl Error {
  /// Render this error against `source`, the text it was parsed from, in a
  /// `rustc`-like format with a snippet and a caret under the offending token.
  ///
  /// ```text
  /// error: expect a value, but found ;
  ///  --> 1:5
  ///   |
  /// 1 | a = ;
  ///   |     ^ expected a value
  /// ```
  ///
  /// Errors that do not carry a source range (type casting, I/O, invalid UTF-8)
  /// are rendered as a single `error:` line.
  ///
  /// # Example
  /// ```rust
  /// use marquage::from_str;
  ///
  /// let source = "age = ;";
  /// match from_str::<marquage::data::Value>(source) {
  ///   Ok(_) => unreachable!(),
  ///   Err(error) => print!("{}", error.report(source)),
  /// }
  /// ```
  pub fn report(&self, source: &str) -> String {
    match self {
      Self::Parse(error) => error.report(source),
      Self::Builtin(error) => error.report(source),
      other => format!("error: {other}\n"),
    }
  }
}

impl From<CastError> for Error {
  fn from(value: CastError) -> Self {
    Self::Cast(value)
  }
}

impl From<ParserError> for Error {
  fn from(value: ParserError) -> Self {
    Self::Parse(value)
  }
}

impl From<BuiltinError> for Error {
  fn from(value: BuiltinError) -> Self {
    Self::Builtin(value)
  }
}

impl From<io::Error> for Error {
  fn from(value: io::Error) -> Self {
    Self::IOError(value)
  }
}
