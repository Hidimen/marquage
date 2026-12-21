use std::fmt::Display;

/// A token produced by the lexer, before syntactic structure is attached.
#[derive(Debug, PartialEq, Clone)]
pub enum Literal {
  Void,

  RawString(String),
  QuotedString(String),

  Boolean(bool),

  FloatNumber(f32),
  UnsignedIntegerNumber(u32),
  SignedIntegerNumber(i32),

  OpenBrace,  // {
  CloseBrace, // }

  OpenParen,  // (
  CloseParen, // )

  OpenBracket,  // [
  CloseBracket, // ]

  Semicolon, // ;
  Comma,     // ,

  Equal, // =

  End,
}

impl Literal {
  /// Whether this literal is a scalar value (not an object, array or
  /// punctuation).
  pub fn is_scalar(&self) -> bool {
    matches!(
      self,
      Self::Void
        | Self::RawString(..)
        | Self::QuotedString(..)
        | Self::Boolean(..)
        | Self::FloatNumber(..)
        | Self::UnsignedIntegerNumber(..)
        | Self::SignedIntegerNumber(..)
    )
  }
}

impl Display for Literal {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      Self::Boolean(b) => write!(f, "{b}"),
      Self::CloseBrace => write!(f, "}}"),
      Self::CloseBracket => write!(f, "]"),
      Self::CloseParen => write!(f, ")"),
      Self::Comma => write!(f, ","),
      Self::End => write!(f, "<end of input>"),
      Self::Equal => write!(f, "="),
      Self::FloatNumber(n) => write!(f, "{n}"),
      Self::OpenBrace => write!(f, "{{"),
      Self::OpenBracket => write!(f, "["),
      Self::OpenParen => write!(f, "("),
      Self::QuotedString(s) => write!(f, "\"{s}\""),
      Self::RawString(s) => write!(f, "{s}"),
      Self::Semicolon => write!(f, ";"),
      Self::SignedIntegerNumber(n) => write!(f, "{n}"),
      Self::UnsignedIntegerNumber(n) => write!(f, "{n}"),
      Self::Void => write!(f, "void"),
    }
  }
}
