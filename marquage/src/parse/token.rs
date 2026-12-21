use crate::parse::{literal::Literal, span::Span};

/// A literal together with the source range it came from.
#[derive(Debug)]
pub struct Token(Literal, Span);

impl Token {
  /// Create a token.
  pub fn new(literal: Literal, span: Span) -> Self {
    Self(literal, span)
  }

  /// Consume the token into its literal and span.
  pub fn split(self) -> (Literal, Span) {
    (self.0, self.1)
  }
}
