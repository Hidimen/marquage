/// Formatting options used by [PrettyGenerator](super::PrettyGenerator).
pub trait Config {
  /// Number of spaces used for one indentation level.
  fn indent(&self) -> usize;
  /// Whether to write a trailing comma after the last array element.
  fn trailing_comma(&self) -> bool;
  /// Whether to put each object entry on its own line.
  fn newline_in_object(&self) -> bool;
  /// Whether to put each array element on its own line.
  fn newline_in_array(&self) -> bool;
  /// Number of spaces around `=`.
  fn equal_space(&self) -> usize;
  /// Number of spaces inside an array on a single line.
  ///
  /// Ignored when [Config::newline_in_array] is `true`.
  fn array_space(&self) -> usize;
  /// Number of spaces inside an object on a single line.
  ///
  /// Ignored when [Config::newline_in_object] is `true`.
  fn object_space(&self) -> usize;
}

/// A configurable [Config] implementation.
#[derive(Debug, Clone, Default)]
pub struct PrettyConfig {
  indent: usize,
  equal_space: usize,
  trailing_comma: bool,
  newline_in_array: bool,
  newline_in_object: bool,
  array_space: usize,
  object_space: usize,
}

impl PrettyConfig {
  /// Create a config with all options set to zero / `false`.
  pub fn new() -> Self {
    Self::default()
  }

  /// Set the indentation width in spaces.
  pub fn indent(mut self, indent: usize) -> Self {
    self.indent = indent;
    self
  }

  /// Set the number of spaces around `=`.
  pub fn equal_space(mut self, equal_space: usize) -> Self {
    self.equal_space = equal_space;
    self
  }

  /// Set whether a trailing comma is written after the last array element.
  pub fn trailing_comma(mut self, trailing_comma: bool) -> Self {
    self.trailing_comma = trailing_comma;
    self
  }

  /// Set whether array elements are placed on separate lines.
  pub fn newline_in_array(mut self, newline_in_array: bool) -> Self {
    self.newline_in_array = newline_in_array;
    self
  }

  /// Set whether object entries are placed on separate lines.
  pub fn newline_in_object(mut self, newline_in_object: bool) -> Self {
    self.newline_in_object = newline_in_object;
    self
  }

  /// Set the number of spaces inside a single-line array.
  pub fn array_space(mut self, array_space: usize) -> Self {
    self.array_space = array_space;
    self
  }

  /// Set the number of spaces inside a single-line object.
  pub fn object_space(mut self, object_space: usize) -> Self {
    self.object_space = object_space;
    self
  }
}

impl Config for PrettyConfig {
  fn indent(&self) -> usize {
    self.indent
  }

  fn trailing_comma(&self) -> bool {
    self.trailing_comma
  }

  fn newline_in_object(&self) -> bool {
    self.newline_in_object
  }

  fn newline_in_array(&self) -> bool {
    self.newline_in_array
  }

  fn equal_space(&self) -> usize {
    self.equal_space
  }

  fn array_space(&self) -> usize {
    self.array_space
  }

  fn object_space(&self) -> usize {
    self.object_space
  }
}
