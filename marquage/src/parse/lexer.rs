use crate::parse::{
  error::LexerError, literal::Literal, position::Position, span::Span, token::Token,
};

/// Characters that terminate a raw string, number or keyword.
const BOUNDARY: &[char] = &[' ', '\t', '\r', '\n', '#', ';', ',', ']', '}', ')', '='];

/// Characters that may not appear directly after a raw string or number.
const FORBIDDEN: &[char] = &['[', '{', '(', '"'];

/// A lexer turning a source string into [Token]s.
pub struct Lexer<'src> {
  src: &'src str,
  offset: usize,
  pos: Position,
}

impl<'src> Lexer<'src> {
  /// Create a lexer over `source`.
  pub fn new(source: &'src str) -> Self {
    Self { src: source, offset: 0, pos: Position::start() }
  }

  /// Lex the next token.
  ///
  /// This operation is lazy, which means [Lexer] only makes progress when called `lex`.
  ///
  /// # Errors
  /// [LexerError] will be returned if encounter an error when lexing.
  pub fn lex(&mut self) -> Result<Token, LexerError> {
    loop {
      self.skip_trivia();
      let Some(ch) = self.peek() else {
        return Ok(Token::new(Literal::End, Span::new(self.pos, self.pos)));
      };

      return match ch {
        '#' => {
          self.skip_comment();
          continue;
        },
        '{' => self.punctuation(Literal::OpenBrace),
        '}' => self.punctuation(Literal::CloseBrace),
        '[' => self.punctuation(Literal::OpenBracket),
        ']' => self.punctuation(Literal::CloseBracket),
        '(' => self.punctuation(Literal::OpenParen),
        ')' => self.punctuation(Literal::CloseParen),
        ';' => self.punctuation(Literal::Semicolon),
        ',' => self.punctuation(Literal::Comma),
        '=' => self.punctuation(Literal::Equal),
        '-' => self.number(true),
        '"' => self.quoted_string(),
        ch if ch.is_ascii_digit() => self.number(false),
        'v' => self.keyword("void", Literal::Void),
        't' => self.keyword("true", Literal::Boolean(true)),
        'f' => self.keyword("false", Literal::Boolean(false)),
        _ => self.raw_string(),
      };
    }
  }

  fn punctuation(&mut self, literal: Literal) -> Result<Token, LexerError> {
    let start = self.pos;
    self.bump();
    Ok(Token::new(literal, Span::new(start, self.pos)))
  }

  /// Lex a keyword (`void`, `true`, `false`) when it is followed by a token
  /// boundary; otherwise fall back to a raw string.
  fn keyword(&mut self, word: &str, literal: Literal) -> Result<Token, LexerError> {
    let rest = &self.src[self.offset..];
    let is_keyword = rest.starts_with(word)
      && rest[word.len()..].chars().next().is_none_or(|ch| BOUNDARY.contains(&ch));
    if !is_keyword {
      return self.raw_string();
    }

    let start = self.pos;
    for _ in word.chars() {
      self.bump();
    }
    Ok(Token::new(literal, Span::new(start, self.pos)))
  }

  /// Lex a quoted string starting at `"`.
  fn quoted_string(&mut self) -> Result<Token, LexerError> {
    let start = self.pos;
    self.bump(); // opening quote
    let mut buffer = String::new();

    loop {
      match self.peek() {
        None => {
          return Err(LexerError::UnexpectedInterruption { span: Span::new(start, self.pos) });
        },
        Some('"') => {
          self.bump();
          return Ok(Token::new(Literal::QuotedString(buffer), Span::new(start, self.pos)));
        },
        Some('\r' | '\n') => {
          return Err(LexerError::UnexpectedNewline { span: Span::new(start, self.pos) });
        },
        Some('\\') => {
          let escape_start = self.pos;
          self.bump(); // backslash
          let decoded = match self.peek() {
            None => {
              return Err(LexerError::UnexpectedInterruption { span: Span::new(start, self.pos) });
            },
            Some('n') => '\n',
            Some('r') => '\r',
            Some('t') => '\t',
            Some('"') => '"',
            Some('\\') => '\\',
            Some(_) => {
              return Err(LexerError::UndefinedEscape {
                span: Span::new(escape_start, Position(escape_start.0, escape_start.1 + 2)),
              });
            },
          };
          self.bump();
          buffer.push(decoded);
        },
        Some(_) => {
          buffer.push(self.bump().expect("peeked a character"));
        },
      }
    }
  }

  /// Lex a number (or a raw string when the text is not numeric).
  fn number(&mut self, negative: bool) -> Result<Token, LexerError> {
    let start = self.pos;
    let start_offset = self.offset;
    self.bump(); // `-` or the first digit
    let mut has_digit = !negative;
    while let Some(ch) = self.peek() {
      if BOUNDARY.contains(&ch) {
        break;
      }
      if FORBIDDEN.contains(&ch) {
        return Err(self.unexpected_literal(ch));
      }
      match ch {
        '.' => {
          // A fractional part needs digits on both sides of the dot, so `-.5`
          // falls back to a raw string, just like `.5` and `-0.`.
          let next_is_digit =
            self.src[self.offset + 1..].chars().next().is_some_and(|c| c.is_ascii_digit());
          if has_digit && next_is_digit {
            self.bump();
            return self.float_number(start, start_offset);
          }
          self.reset(start, start_offset);
          return self.raw_string();
        },
        ch if ch.is_ascii_digit() => {
          has_digit = true;
          self.bump();
        },
        _ => {
          self.reset(start, start_offset);
          return self.raw_string();
        },
      }
    }

    let text = &self.src[start_offset..self.offset];
    let literal = if negative {
      Literal::SignedIntegerNumber(
        text.parse().map_err(|_| LexerError::InvalidNumber { span: Span::new(start, self.pos) })?,
      )
    } else {
      Literal::UnsignedIntegerNumber(
        text.parse().map_err(|_| LexerError::InvalidNumber { span: Span::new(start, self.pos) })?,
      )
    };
    Ok(Token::new(literal, Span::new(start, self.pos)))
  }

  /// Lex the fractional part of a number, after the dot was consumed.
  fn float_number(&mut self, start: Position, start_offset: usize) -> Result<Token, LexerError> {
    while let Some(ch) = self.peek() {
      if BOUNDARY.contains(&ch) {
        break;
      }
      if FORBIDDEN.contains(&ch) {
        return Err(self.unexpected_literal(ch));
      }
      if ch.is_ascii_digit() {
        self.bump();
      } else {
        self.reset(start, start_offset);
        return self.raw_string();
      }
    }

    let text = &self.src[start_offset..self.offset];
    let value =
      text.parse().map_err(|_| LexerError::InvalidNumber { span: Span::new(start, self.pos) })?;
    Ok(Token::new(Literal::FloatNumber(value), Span::new(start, self.pos)))
  }

  /// Lex an unquoted single-line string.
  fn raw_string(&mut self) -> Result<Token, LexerError> {
    let start = self.pos;
    let start_offset = self.offset;

    while let Some(ch) = self.peek() {
      if BOUNDARY.contains(&ch) {
        break;
      }
      if FORBIDDEN.contains(&ch) {
        return Err(self.unexpected_literal(ch));
      }
      self.bump();
    }

    let text = self.src[start_offset..self.offset].to_string();
    Ok(Token::new(Literal::RawString(text), Span::new(start, self.pos)))
  }

  fn unexpected_literal(&self, ch: char) -> LexerError {
    LexerError::UnexpectedLiteral {
      literal: ch.to_string(),
      span: Span::new(self.pos, Position(self.pos.0, self.pos.1 + 1)),
    }
  }

  /// Skip spaces, tabs and line breaks.
  fn skip_trivia(&mut self) {
    while let Some(ch) = self.peek() {
      match ch {
        ' ' | '\t' => {
          self.bump();
        },
        '\r' | '\n' => self.consume_newline(),
        _ => break,
      }
    }
  }

  /// Skip a comment from `#` to (but not including) the next line break.
  fn skip_comment(&mut self) {
    while let Some(ch) = self.peek() {
      if ch == '\r' || ch == '\n' {
        break;
      }
      self.bump();
    }
  }

  /// Consume one line break, treating CRLF as a single break.
  fn consume_newline(&mut self) {
    if self.peek() == Some('\r') && self.src[self.offset + 1..].starts_with('\n') {
      self.offset += 2;
    } else {
      self.offset += 1;
    }
    self.pos.add_line_by(1);
  }

  fn peek(&self) -> Option<char> {
    self.src[self.offset..].chars().next()
  }

  /// Consume the next non-newline character and advance the column.
  fn bump(&mut self) -> Option<char> {
    let ch = self.peek()?;
    debug_assert!(ch != '\n' && ch != '\r', "newlines must be consumed with consume_newline");
    self.offset += ch.len_utf8();
    self.pos.add_column();
    Some(ch)
  }

  fn reset(&mut self, pos: Position, offset: usize) {
    self.pos = pos;
    self.offset = offset;
  }
}
