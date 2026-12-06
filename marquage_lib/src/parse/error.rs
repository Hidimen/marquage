//! Parse module's error.
use std::{error::Error, fmt::Display};

use crate::parse::{literal::Literal, span::Span};

/// Upper-case the first character of a message, so that [Display] keeps the
/// historical sentence style while [crate::parse::diagnostic] renders the
/// shorter lower-case form used after `error:`.
fn capitalize(message: &str) -> String {
  let mut chars = message.chars();
  match chars.next() {
    Some(first) => first.to_uppercase().chain(chars).collect(),
    None => String::new(),
  }
}

/// Lexer error.
#[derive(Debug)]
pub enum LexerError {
  /// An unexpected literal detected.
  UnexpectedLiteral {
    literal: String,
    span: Span,
  },
  /// A number literal is malformed or does not fit its integer type.
  InvalidNumber {
    span: Span,
  },
  /// Unexpected end.
  UnexpectedInterruption {
    span: Span,
  },
  /// Unexpected newline in a string.
  UnexpectedNewline {
    span: Span,
  },
  /// Unknown escape.
  UndefinedEscape {
    span: Span,
  },
  InvalidFunctionName,
}

impl LexerError {
  /// The problem, without position information.
  ///
  /// This is the text rendered after `error:` by
  /// [`ParserError::report`](crate::parse::ParserError::report).
  pub fn message(&self) -> String {
    match self {
      Self::UnexpectedLiteral { literal, .. } => format!("unexpected literal {literal}"),
      Self::InvalidNumber { .. } => "invalid number".to_string(),
      Self::UnexpectedInterruption { .. } => "unexpected end of input".to_string(),
      Self::UnexpectedNewline { .. } => "unexpected newline".to_string(),
      Self::UndefinedEscape { .. } => "undefined escape".to_string(),
      Self::InvalidFunctionName => "invalid function name".to_string(),
    }
  }

  /// A short label shown under the caret of a rendered diagnostic.
  pub fn label(&self) -> &'static str {
    match self {
      Self::UnexpectedLiteral { .. } => "unexpected token",
      Self::InvalidNumber { .. } => "invalid number",
      Self::UnexpectedInterruption { .. } => "unexpected end of input",
      Self::UnexpectedNewline { .. } => "newline in a string",
      Self::UndefinedEscape { .. } => "undefined escape",
      Self::InvalidFunctionName => "invalid function name",
    }
  }

  /// The source range this error refers to, if it has one.
  pub fn span(&self) -> Option<Span> {
    match self {
      Self::UnexpectedLiteral { span, .. }
      | Self::InvalidNumber { span }
      | Self::UnexpectedInterruption { span }
      | Self::UnexpectedNewline { span }
      | Self::UndefinedEscape { span } => Some(*span),
      Self::InvalidFunctionName => None,
    }
  }
}

impl Display for LexerError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self.span() {
      Some(span) => write!(
        f,
        "{} occurred in line {line}, column {column}",
        capitalize(&self.message()),
        line = span.start.0,
        column = span.start.1
      ),
      None => write!(f, "{}", capitalize(&self.message())),
    }
  }
}

impl Error for LexerError {}

/// Parser error
#[derive(Debug)]
pub enum ParserError {
  /// Representing [LexerError].
  LexingError(LexerError),
  /// Expect a key.
  ExpectKey(Literal, Span),
  /// Expect a value.
  ExpectValue(Literal, Span),
  /// Expect a brace.
  ExpectBrace(Literal, Span),
  /// Expect an equal mark.
  ExpectEqual(Literal, Span),
  /// Expect a semicolon.
  ExpectSemicolon(Literal, Span),
  /// Expect a comma or a close bracket.
  ExpectCommaOrCloseBracket(Literal, Span),
  /// Unexpected close brace.
  UnexpectedCloseBrace(Span),
  /// Objects and arrays are nested deeper than the parser allows.
  NestingTooDeep { limit: usize, span: Span },
}

impl ParserError {
  /// The problem, without position information.
  ///
  /// This is the text rendered after `error:` by [ParserError::report].
  pub fn message(&self) -> String {
    match self {
      Self::LexingError(e) => e.message(),
      Self::ExpectKey(literal, _) => format!("expect a key, but found {literal}"),
      Self::ExpectValue(literal, _) => format!("expect a value, but found {literal}"),
      Self::ExpectBrace(literal, _) => format!("expect a close brace, but found {literal}"),
      Self::ExpectEqual(literal, _) => format!("expect an equal mark, but found {literal}"),
      Self::ExpectSemicolon(literal, _) => format!("expect a semicolon, but found {literal}"),
      Self::ExpectCommaOrCloseBracket(literal, _) => {
        format!("expect a comma or close bracket, but found {literal}")
      },
      Self::UnexpectedCloseBrace(_) => "unexpected close brace".to_string(),
      Self::NestingTooDeep { limit, .. } => {
        format!("objects and arrays cannot be nested deeper than {limit}")
      },
    }
  }

  /// A short label shown under the caret of a rendered diagnostic.
  pub fn label(&self) -> &'static str {
    match self {
      Self::LexingError(e) => e.label(),
      Self::ExpectKey(..) => "expected a key",
      Self::ExpectValue(..) => "expected a value",
      Self::ExpectBrace(..) => "expected `}`",
      Self::ExpectEqual(..) => "expected `=`",
      Self::ExpectSemicolon(..) => "expected `;`",
      Self::ExpectCommaOrCloseBracket(..) => "expected `,` or `]`",
      Self::UnexpectedCloseBrace(..) => "unexpected `}`",
      Self::NestingTooDeep { .. } => "nesting too deep",
    }
  }

  /// The source range this error refers to, if it has one.
  pub fn span(&self) -> Option<Span> {
    match self {
      Self::LexingError(e) => e.span(),
      Self::ExpectKey(_, span)
      | Self::ExpectValue(_, span)
      | Self::ExpectBrace(_, span)
      | Self::ExpectEqual(_, span)
      | Self::ExpectSemicolon(_, span)
      | Self::ExpectCommaOrCloseBracket(_, span)
      | Self::UnexpectedCloseBrace(span) => Some(*span),
      Self::NestingTooDeep { span, .. } => Some(*span),
    }
  }
}

impl Display for ParserError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    if let Self::LexingError(e) = self {
      return write!(f, "{e}");
    }
    match self.span() {
      Some(span) => write!(
        f,
        "{} in line {line}, column {column}",
        capitalize(&self.message()),
        line = span.start.0,
        column = span.start.1
      ),
      None => write!(f, "{}", capitalize(&self.message())),
    }
  }
}

impl From<LexerError> for ParserError {
  fn from(value: LexerError) -> Self {
    Self::LexingError(value)
  }
}

impl Error for ParserError {}
