/// A 1-based line/column position in the source text.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct Position(pub usize, pub usize);

impl Position {
  /// Create the position at the start of a file.
  pub fn start() -> Self {
    Self(1, 1)
  }

  /// Add `step` to the column counter, returning the previous position.
  pub fn add_column_by(&mut self, step: usize) -> Position {
    let previous = *self;
    self.1 += step;
    previous
  }

  /// Add `step` to the line counter and reset the column to 1, returning the
  /// previous position.
  pub fn add_line_by(&mut self, step: usize) -> Position {
    let previous = *self;
    self.0 += step;
    self.1 = 1;
    previous
  }

  /// Advance the column counter by one.
  pub fn add_column(&mut self) {
    self.1 += 1;
  }
}

impl From<(usize, usize)> for Position {
  fn from(value: (usize, usize)) -> Self {
    Position(value.0, value.1)
  }
}
