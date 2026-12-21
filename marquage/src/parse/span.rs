use crate::parse::position::Position;

/// A half-open range of source code, from `start` (inclusive) to `end`
/// (exclusive), expressed as line/column positions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
  pub(crate) start: Position,
  pub(crate) end: Position,
}

impl Span {
  /// Create a span.
  ///
  /// # Panics
  /// Panics if `start` is after `end`.
  pub fn new(start: Position, end: Position) -> Self {
    assert!(start <= end, "start is bigger than end");
    Self { start, end }
  }

  pub fn is_same_line(&self, other: &Self) -> bool {
    self.end.0 == other.end.0
  }
}
