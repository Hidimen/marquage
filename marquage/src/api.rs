use std::{fs, path::Path};

use crate::{
  Parseable, builtin,
  error::Error,
  parse::{Lexer, Parser},
};

/// Parse from [str].
///
/// # Errors
/// [Error] will be returned when errors occur in parsing stage or type casting.
pub fn from_str<T: Parseable>(data: &str) -> Result<T, Error> {
  from_str_with_base(data, None, None)
}

fn from_str_with_base<T: Parseable>(
  data: &str, base_dir: Option<&Path>, root: Option<&Path>,
) -> Result<T, Error> {
  let expanded = builtin::expand_source(data, base_dir, root)?;
  let lexer = Lexer::new(&expanded);
  let parser = Parser::new(lexer);
  let data = parser.parse()?;
  T::parse(data).map_err(Error::Cast)
}

/// Parse from a [u8] slice.
///
/// # Errors
/// [Error] will be returned when errors occur in parsing stage, type casting or string building.
pub fn from_slice<T: Parseable>(data: &[u8]) -> Result<T, Error> {
  match std::str::from_utf8(data) {
    Ok(v) => from_str(v),
    Err(_) => Err(Error::InvalidSlice),
  }
}

/// Parse from a [u8] slice.
///
/// # Errors
/// [Error] will be returned when errors occur in parsing stage and type casting.
///
/// # Safety
/// Ensure that [u8] slice represents a valid UTF-8 string.
pub unsafe fn from_slice_unchecked<T: Parseable>(data: &[u8]) -> Result<T, Error> {
  from_str(unsafe { std::str::from_utf8_unchecked(data) })
}

/// Parse from a file.
///
/// # Errors
/// [Error] will be returned when errors occur in parsing stage, type casting or io failures.
pub fn from_file<T: Parseable, P: AsRef<Path>>(path: P) -> Result<T, Error> {
  let path = path.as_ref();
  let content = fs::read_to_string(path)?;
  let base_dir =
    path.parent().filter(|dir| !dir.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));

  from_str_with_base(&content, Some(base_dir), Some(path))
}
