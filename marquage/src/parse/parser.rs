use std::collections::HashSet;

use crate::{
  Map,
  data::Value,
  parse::{error::ParserError, lexer::Lexer, literal::Literal, span::Span},
};

/// How deep objects and arrays may be nested.
///
/// The parser is recursive, so this limit keeps a hostile or accidental deeply
/// nested document from overflowing the stack.
const MAX_NESTING_DEPTH: usize = 256;

/// A parser parsing tokens from a [Lexer].
pub struct Parser<'parser> {
  lexer: Lexer<'parser>,
  depth: usize,
}

impl<'parser> Parser<'parser> {
  /// Create a parser.
  pub fn new(lexer: Lexer<'parser>) -> Self {
    Self { lexer, depth: 0 }
  }

  /// Parse the whole input as a top-level object body.
  ///
  /// # Errors
  /// [ParserError] will be returned if encounter errors when parsing.
  pub fn parse(mut self) -> Result<Value, ParserError> {
    self.parse_object_body(false)
  }

  /// Parse entries until the closing brace (when `braced`) or end of input.
  fn parse_object_body(&mut self, braced: bool) -> Result<Value, ParserError> {
    let mut map = Map::new();
    // Keys defined more than once. Their values are collected into an array, so
    // an array written by the user is never confused with the array built here.
    let mut repeated = HashSet::new();

    loop {
      let (literal, span) = self.next()?;
      match literal {
        Literal::QuotedString(key) | Literal::RawString(key) => {
          self.expect_equal(&span)?;
          let (value, needs_semicolon, value_span) = self.parse_value(&span)?;
          if needs_semicolon {
            self.expect_semicolon(&value_span)?;
          }
          insert_entry(&mut map, &mut repeated, key, value);
        },
        Literal::End if braced => return Err(ParserError::ExpectBrace(literal, span)),
        Literal::End => return Ok(Value::Object(map)),
        Literal::CloseBrace if braced => return Ok(Value::Object(map)),
        Literal::CloseBrace => return Err(ParserError::UnexpectedCloseBrace(span)),
        _ => return Err(ParserError::ExpectKey(literal, span)),
      }
    }
  }

  /// Parse `[ value, value, ... ]`, returning the array and the `]` span.
  fn parse_array(&mut self) -> Result<(Value, Span), ParserError> {
    let mut elements = Vec::new();
    let mut expect_element = true;

    loop {
      let (literal, span) = self.next()?;
      if matches!(literal, Literal::CloseBracket) {
        return Ok((Value::Array(elements), span));
      }

      if expect_element {
        elements.push(self.parse_element(literal, span)?);
        expect_element = false;
      } else if matches!(literal, Literal::Comma) {
        expect_element = true;
      } else {
        return Err(ParserError::ExpectCommaOrCloseBracket(literal, span));
      }
    }
  }

  /// Parse the value after `key =`.
  ///
  /// Returns the value, whether a `;` must follow it, and the span that the
  /// `;` has to share a line with.
  fn parse_value(&mut self, equal_span: &Span) -> Result<(Value, bool, Span), ParserError> {
    let (literal, span) = self.next()?;
    match literal {
      Literal::OpenBrace => {
        let value = self.nested(span, |p| p.parse_object_body(true))?;
        Ok((value, false, span))
      },
      Literal::OpenBracket => {
        let (value, close_span) = self.nested(span, Parser::parse_array)?;
        Ok((value, true, close_span))
      },
      other if other.is_scalar() && span.is_same_line(equal_span) => {
        Ok((scalar_value(other), true, span))
      },
      other => Err(ParserError::ExpectValue(other, span)),
    }
  }

  /// Parse one array element.
  fn parse_element(&mut self, literal: Literal, span: Span) -> Result<Value, ParserError> {
    match literal {
      Literal::OpenBrace => self.nested(span, |p| p.parse_object_body(true)),
      Literal::OpenBracket => {
        let (value, _) = self.nested(span, Parser::parse_array)?;
        Ok(value)
      },
      other if other.is_scalar() => Ok(scalar_value(other)),
      other => Err(ParserError::ExpectValue(other, span)),
    }
  }

  /// Run a recursive parse with one more nesting level, enforcing
  /// [MAX_NESTING_DEPTH]. `span` is the opening bracket that started the level.
  fn nested<T>(
    &mut self, span: Span, parse: impl FnOnce(&mut Self) -> Result<T, ParserError>,
  ) -> Result<T, ParserError> {
    if self.depth == MAX_NESTING_DEPTH {
      return Err(ParserError::NestingTooDeep { limit: MAX_NESTING_DEPTH, span });
    }
    self.depth += 1;
    let result = parse(self);
    self.depth -= 1;
    result
  }

  fn expect_equal(&mut self, key_span: &Span) -> Result<(), ParserError> {
    let (literal, span) = self.next()?;
    if matches!(literal, Literal::Equal) && span.is_same_line(key_span) {
      Ok(())
    } else {
      Err(ParserError::ExpectEqual(literal, span))
    }
  }

  fn expect_semicolon(&mut self, value_span: &Span) -> Result<(), ParserError> {
    let (literal, span) = self.next()?;
    if matches!(literal, Literal::Semicolon) && span.is_same_line(value_span) {
      Ok(())
    } else {
      Err(ParserError::ExpectSemicolon(literal, span))
    }
  }

  fn next(&mut self) -> Result<(Literal, Span), ParserError> {
    Ok(self.lexer.lex()?.split())
  }
}

/// Convert a scalar literal into its [Value].
fn scalar_value(literal: Literal) -> Value {
  match literal {
    Literal::Void => Value::Void,
    Literal::RawString(s) => Value::RawString(s),
    Literal::QuotedString(s) => Value::QuotedString(s),
    Literal::Boolean(b) => Value::Boolean(b),
    Literal::FloatNumber(n) => Value::FloatNumber(n),
    Literal::UnsignedIntegerNumber(n) => Value::UnsignedIntegerNumber(n),
    Literal::SignedIntegerNumber(n) => Value::SignedIntegerNumber(n),
    other => unreachable!("not a scalar literal: {other:?}"),
  }
}

/// Insert an entry into `map`.
///
/// `Marquage` allows a key to be defined more than once. Every occurrence is
/// collected into a [`Value::Array`], so `a = 1; a = 2;` gives `Array([1, 2])`
/// and can be parsed into a `Vec<T>`. A key defined only once keeps its own
/// value.
///
/// An array written by the user is never flattened, so the array's length always
/// equals the count of the key's definitions: `a = [1, 2]; a = [3];` gives
/// `Array([Array([1, 2]), Array([3])])`. `repeated` records the keys whose
/// value has already been turned into an array, telling them apart from the
/// arrays written by the user.
fn insert_entry(map: &mut Map, repeated: &mut HashSet<String>, key: String, value: Value) {
  let Some(slot) = map.get_mut(&key) else {
    map.insert(key, value);
    return;
  };

  if repeated.contains(&key) {
    if let Value::Array(arr) = slot {
      arr.push(value);
    }
  } else {
    let first = std::mem::replace(slot, Value::Void);
    *slot = Value::Array(vec![first, value]);
    repeated.insert(key);
  }
}
