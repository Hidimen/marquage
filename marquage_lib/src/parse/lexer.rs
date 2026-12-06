use crate::parse::{
  error::LexerError, literal::Literal, position::Position, source_map::SourceMap, span::Span,
  token::Token,
};

/// A string lexer.
pub struct Lexer<'lex> {
  map: SourceMap<'lex>,
  pos: Position,
}

impl<'lex> Lexer<'lex> {
  /// Create a lexer.
  pub fn new<'raw>(raw: &'raw str) -> Self
  where
    'raw: 'lex,
  {
    Self { map: SourceMap::new(raw), pos: Position(1, 1) }
  }

  /// Lex next token.
  ///
  /// This operation is lazy, which means [Lexer] only makes progress when called `lex`.
  ///
  /// # Errors
  /// [LexerError] will be returned if encounter an error when lexing.
  pub fn lex(&mut self) -> Result<Token, LexerError> {
    // A loop instead of recursion: a file made of only comment lines would
    // otherwise recurse once per line and overflow the stack.
    loop {
      let Some((s, offset)) = self.skipping_advance() else {
        return Ok(Self::create_token(Literal::End, self.pos, self.pos, (0, 0)));
      };
      let legacy_pos = self.pos.add_column_by(1);
      let current_pos = self.pos;
      match s {
        "{" => {
          return Ok(Self::create_token(
            Literal::OpenBrace,
            legacy_pos,
            current_pos,
            (offset, offset + 1),
          ));
        },
        "}" => {
          return Ok(Self::create_token(
            Literal::CloseBrace,
            legacy_pos,
            current_pos,
            (offset, offset + 1),
          ));
        },
        "[" => {
          return Ok(Self::create_token(
            Literal::OpenBracket,
            legacy_pos,
            current_pos,
            (offset, offset + 1),
          ));
        },
        "]" => {
          return Ok(Self::create_token(
            Literal::CloseBracket,
            legacy_pos,
            current_pos,
            (offset, offset + 1),
          ));
        },
        "(" => {
          return Ok(Self::create_token(
            Literal::OpenParen,
            legacy_pos,
            current_pos,
            (offset, offset + 1),
          ));
        },
        ")" => {
          return Ok(Self::create_token(
            Literal::CloseParen,
            legacy_pos,
            current_pos,
            (offset, offset + 1),
          ));
        },
        ";" => {
          return Ok(Self::create_token(
            Literal::Semicolon,
            legacy_pos,
            current_pos,
            (offset, offset + 1),
          ));
        },
        "," => {
          return Ok(Self::create_token(
            Literal::Comma,
            legacy_pos,
            current_pos,
            (offset, offset + 1),
          ));
        },
        // "@" => self.handle_function(offset, legacy_pos),
        "=" => {
          return Ok(Self::create_token(
            Literal::Equal,
            legacy_pos,
            current_pos,
            (offset, offset + 1),
          ));
        },
        "-" => return self.handle_number(offset, legacy_pos, true),
        "#" => {
          self.handle_comment();
          continue;
        },
        "\"" => return self.handle_quoted_string(offset, legacy_pos),
        other if self.is_digital(other) => return self.handle_number(offset, legacy_pos, false),
        "v" => return self.handle_void(offset, legacy_pos),
        "t" => return self.handle_true(offset, legacy_pos),
        "f" => return self.handle_false(offset, legacy_pos),
        _ => return self.handle_raw_string(offset, legacy_pos),
      }
    }
  }

  fn handle_void(&mut self, start_offset: usize, start: Position) -> Result<Token, LexerError> {
    let remains = ["o", "i", "d"];
    for i in remains {
      if let Some((s, _)) = self.advance()
        && s == i
      {
        self.pos.add_column();
        continue;
      } else {
        self.map.move_to(start_offset);
        self.pos = start;
        return self.handle_raw_string(start_offset, start);
      }
    }

    if self.is_keyword_boundary() {
      Ok(Self::create_token(Literal::Void, start, self.pos, (start_offset, self.current_offset())))
    } else {
      self.map.move_to(start_offset);
      self.pos = start;
      self.handle_raw_string(start_offset, start)
    }
  }

  fn handle_true(&mut self, start_offset: usize, start: Position) -> Result<Token, LexerError> {
    let remains = ["r", "u", "e"];
    for i in remains {
      if let Some((s, _)) = self.advance()
        && s == i
      {
        self.pos.add_column();
        continue;
      } else {
        self.map.move_to(start_offset);
        self.pos = start;
        return self.handle_raw_string(start_offset, start);
      }
    }

    if self.is_keyword_boundary() {
      Ok(Self::create_token(
        Literal::Boolean(true),
        start,
        self.pos,
        (start_offset, self.current_offset()),
      ))
    } else {
      self.map.move_to(start_offset);
      self.pos = start;
      self.handle_raw_string(start_offset, start)
    }
  }

  fn handle_false(&mut self, start_offset: usize, start: Position) -> Result<Token, LexerError> {
    let remains = ["a", "l", "s", "e"];
    for i in remains {
      if let Some((s, _)) = self.advance()
        && s == i
      {
        self.pos.add_column();
        continue;
      } else {
        self.map.move_to(start_offset);
        self.pos = start;
        return self.handle_raw_string(start_offset, start);
      }
    }

    if self.is_keyword_boundary() {
      Ok(Self::create_token(
        Literal::Boolean(false),
        start,
        self.pos,
        (start_offset, self.current_offset()),
      ))
    } else {
      self.map.move_to(start_offset);
      self.pos = start;
      self.handle_raw_string(start_offset, start)
    }
  }

  fn handle_quoted_string(
    &mut self, start_offset: usize, start: Position,
  ) -> Result<Token, LexerError> {
    let mut buffer: Vec<u8> = Vec::new();
    let mut cache = start_offset + 1;
    while let Some((s, offset)) = self.advance() {
      match s {
        "\r" | "\n" => {
          return Err(LexerError::UnexpectedNewline {
            span: Span::new(start, self.pos, (start_offset, self.current_offset())),
          });
        },
        "\"" => {
          buffer.extend_from_slice(self.map.get_by_offset(cache, offset).as_bytes());
          self.pos.add_column();
          return Ok(Self::create_token(
            Literal::QuotedString(String::from_utf8_lossy(&buffer).to_string()),
            start,
            self.pos,
            (start_offset, self.current_offset()),
          ));
        },
        "\\" => {
          // The position of the backslash, used to underline `\x` precisely.
          let escape_start = self.pos;
          // The backslash itself also takes a column, otherwise every escape
          // would shift the columns of the following tokens by one.
          self.pos.add_column();
          if let Some(s) = self.peek() {
            if s == "n" {
              self.consume();
              self.pos.add_column();
              buffer.extend_from_slice(
                self.map.get_by_offset(cache, self.current_offset() - 2).as_bytes(),
              );
              buffer.extend_from_slice(b"\n");
              cache = self.current_offset();
              continue;
            } else if s == "r" {
              self.consume();
              self.pos.add_column();
              buffer.extend_from_slice(
                self.map.get_by_offset(cache, self.current_offset() - 2).as_bytes(),
              );
              buffer.extend_from_slice(b"\r");
              cache = self.current_offset();
              continue;
            } else if s == "t" {
              self.consume();
              self.pos.add_column();
              buffer.extend_from_slice(
                self.map.get_by_offset(cache, self.current_offset() - 2).as_bytes(),
              );
              buffer.extend_from_slice(b"\t");
              cache = self.current_offset();
              continue;
            } else {
              return Err(LexerError::UndefinedEscape {
                span: Span::new(
                  escape_start,
                  Position(escape_start.0, escape_start.1 + 2),
                  (self.current_offset() - 1, self.current_offset() + 1),
                ),
              });
            }
          } else {
            return Err(LexerError::UnexpectedInterruption {
              span: Span::new(start, self.pos, (self.current_offset() - 1, self.current_offset())),
            });
          }
        },
        _ => {
          self.pos.add_column();
          continue;
        },
      }
    }

    Err(LexerError::UnexpectedInterruption {
      span: Span::new(start, self.pos, (start_offset, self.current_offset())),
    })
  }

  /// Skip a comment starting at `#` up to (but not including) the line break.
  ///
  /// Both LF and CR terminate a comment, so a file using CRLF or bare CR line
  /// endings never loses code to a comment. Comments are transparent to the
  /// parser: [Lexer::lex] re-lexes the next token instead of emitting a
  /// `Comment` literal.
  fn handle_comment(&mut self) {
    while let Some((s, _)) = self.advance() {
      if s == "\n" || s == "\r" {
        self.map.back();
        break;
      }
      self.pos.add_column();
    }
  }

  fn handle_number(
    &mut self, start_offset: usize, start: Position, neg: bool,
  ) -> Result<Token, LexerError> {
    // The character that started this token (`-` or a digit) has already been
    // consumed by `skipping_advance`, so a negative number has no digit yet.
    let mut has_digit = !neg;
    while let Some((s, _)) = self.advance() {
      match s {
        " " | "\t" | "\r" | "\n" | "#" | ";" | "," | "]" | "}" | ")" | "=" => {
          self.back();
          break;
        },
        other if other == "[" || other == "{" || other == "(" || other == "\"" => {
          return Err(self.unexpected_literal(other));
        },
        "." => {
          // A fractional part needs digits on both sides of the dot, so `-.5`
          // falls back to a raw string, just like `.5` and `-0.`.
          if has_digit
            && let Some(p) = self.peek()
            && self.is_digital(p)
          {
            return self.handle_float_number(start_offset, start);
          } else {
            return self.handle_raw_string(start_offset, start);
          }
        },
        other if self.is_digital(other) => {
          has_digit = true;
          self.pos.add_column();
          continue;
        },
        _ => {
          return self.handle_raw_string(start_offset, start);
        },
      }
    }

    let offsets = (start_offset, self.current_offset());
    let span = Span::new(start, self.pos, offsets);
    let text = self.map.get_by_offset(offsets.0, offsets.1);
    let literal = if neg {
      Literal::SignedIntegerNumber(text.parse().map_err(|_| LexerError::InvalidNumber { span })?)
    } else {
      Literal::UnsignedIntegerNumber(text.parse().map_err(|_| LexerError::InvalidNumber { span })?)
    };
    Ok(Self::create_token(literal, start, self.pos, offsets))
  }

  fn handle_float_number(
    &mut self, start_offset: usize, start: Position,
  ) -> Result<Token, LexerError> {
    while let Some((s, _)) = self.advance() {
      match s {
        " " | "\t" | "\r" | "\n" | "#" | ";" | "," | "]" | "}" | ")" | "=" => {
          self.back();
          break;
        },
        other if other == "[" || other == "{" || other == "(" || other == "\"" => {
          return Err(self.unexpected_literal(other));
        },
        other if self.is_digital(other) => {
          self.pos.add_column();
          continue;
        },
        _ => {
          return self.handle_raw_string(start_offset, start);
        },
      }
    }

    let offsets = (start_offset, self.current_offset());
    let span = Span::new(start, self.pos, offsets);
    let value = self
      .map
      .get_by_offset(offsets.0, offsets.1)
      .parse()
      .map_err(|_| LexerError::InvalidNumber { span })?;
    Ok(Self::create_token(Literal::FloatNumber(value), start, self.pos, offsets))
  }

  fn handle_raw_string(
    &mut self, start_offset: usize, start: Position,
  ) -> Result<Token, LexerError> {
    while let Some((s, _)) = self.advance() {
      match s {
        " " | "\t" | "\r" | "\n" | "#" | ";" | "," | "]" | "}" | ")" | "=" => {
          self.back();
          break;
        },
        other if other == "[" || other == "{" || other == "(" || other == "\"" => {
          return Err(self.unexpected_literal(other));
        },
        _ => {
          self.pos.add_column();
          continue;
        },
      }
    }

    Ok(Self::create_token(
      Literal::RawString(self.map.get_by_offset(start_offset, self.current_offset()).into()),
      start,
      self.pos,
      (start_offset, self.current_offset()),
    ))
  }

  // /// Lex a function call, whose leading `@` has already been consumed.
  // ///
  // /// The syntax is `@name(arg, arg, ...)`. The `@`, the name and the open paren
  // /// must be on the same line: a newline before the open paren is rejected, while
  // /// spaces are allowed (both around the name and before the open paren). Arguments
  // /// are separated by commas, and both an empty argument list and a trailing comma
  // /// are accepted.
  // fn handle_function(&mut self, start_offset: usize, start: Position) -> Result<Token, LexerError> {
  //   // The name is not built char by char: its offsets are remembered instead, so
  //   // that it can be sliced out of the source map once its boundary is known.
  //   let name_start = self.current_offset();
  //   let name_end;

  //   'name: {
  //     // Read the name up to the blank or the open paren terminating it.
  //     loop {
  //       match self.advance() {
  //         Some(("(", _)) => {
  //           name_end = self.current_offset() - 1;
  //           self.pos.add_column();
  //           break 'name;
  //         },
  //         Some((" " | "\t", _)) => {
  //           if self.current_offset() - 1 == name_start {
  //             // Nothing between `@` and the blank: the name is empty.
  //             return Err(LexerError::InvalidFunctionName);
  //           }
  //           name_end = self.current_offset() - 1;
  //           break;
  //         },
  //         Some(("\r" | "\n", _)) => {
  //           return Err(LexerError::UnexpectedNewline {
  //             span: Span::new(start, self.pos, (self.current_offset() - 1, self.current_offset())),
  //           });
  //         },
  //         Some((
  //           ch @ ("[" | "]" | "{" | "}" | ")" | "\"" | "\'" | "#" | ";" | "," | "=" | "@"),
  //           _,
  //         )) => {
  //           return Err(LexerError::UnexpectedLiteral {
  //             literal: ch.into(),
  //             span: Span::new(start, self.pos, (self.current_offset() - 1, self.current_offset())),
  //           });
  //         },
  //         Some((_, _)) => {
  //           self.pos.add_column();
  //           continue;
  //         },
  //         None => return Err(LexerError::UnexpectedInterruption),
  //       }
  //     }

  //     // Skip the blanks between the name and the open paren, which must be on the same line.
  //     loop {
  //       match self.advance() {
  //         Some((" " | "\t", _)) => self.pos.add_column(),
  //         Some(("(", _)) => {
  //           self.pos.add_column();
  //           break 'name;
  //         },
  //         Some(("\r" | "\n", _)) => {
  //           return Err(LexerError::UnexpectedNewline {
  //             span: Span::new(start, self.pos, (self.current_offset() - 1, self.current_offset())),
  //           });
  //         },
  //         Some((other, _)) => {
  //           return Err(LexerError::UnexpectedLiteral {
  //             literal: other.into(),
  //             span: Span::new(start, self.pos, (self.current_offset() - 1, self.current_offset())),
  //           });
  //         },
  //         None => return Err(LexerError::UnexpectedInterruption),
  //       }
  //     }
  //   }

  //   // A name is an identifier: it must start with a letter or `_`, and continue with
  //   // letters, digits or `_`.
  //   let name = self.map.get_by_offset(name_start, name_end);
  //   let valid_name = name.chars().next().is_some_and(|ch| ch.is_alphabetic() || ch == '_')
  //     && name.chars().all(|ch| ch.is_alphanumeric() || ch == '_');
  //   if !valid_name {
  //     return Err(LexerError::InvalidFunctionName);
  //   }

  //   let mut args: Vec<Literal> = vec![];
  //   // Whether a comma is required before the next argument.
  //   let mut expect_comma = false;

  //   loop {
  //     let Some((s, offset)) = self.skipping_advance() else {
  //       return Err(LexerError::UnexpectedInterruption);
  //     };
  //     let legacy_pos = self.pos.add_column_by(1);

  //     match s {
  //       ")" => break,
  //       // Comments are transparent, and never make a comma required.
  //       "#" => {
  //         self.handle_comment();
  //         continue;
  //       },
  //       "," => {
  //         if !expect_comma {
  //           return Err(LexerError::UnexpectedLiteral {
  //             literal: s.into(),
  //             span: Span::new(start, self.pos, (offset, self.current_offset())),
  //           });
  //         }
  //         expect_comma = false;
  //         continue;
  //       },
  //       // Two arguments in a row, but no comma between them.
  //       _ if expect_comma => {
  //         return Err(LexerError::UnexpectedLiteral {
  //           literal: s.into(),
  //           span: Span::new(start, self.pos, (offset, self.current_offset())),
  //         });
  //       },
  //       _ => {
  //         let token = match s {
  //           "@" => self.handle_function(offset, legacy_pos),
  //           "-" => self.handle_number(offset, legacy_pos, true),
  //           "\"" => self.handle_quoted_string(offset, legacy_pos),
  //           other if self.is_digital(other) => self.handle_number(offset, legacy_pos, false),
  //           "v" => self.handle_void(offset, legacy_pos),
  //           "t" => self.handle_true(offset, legacy_pos),
  //           "f" => self.handle_false(offset, legacy_pos),
  //           _ => self.handle_raw_string(offset, legacy_pos),
  //         }?;
  //         args.push(token.get_literal());
  //         expect_comma = true;
  //       },
  //     }
  //   }

  //   Ok(Self::create_token(
  //     Literal::Function(name.to_string(), args),
  //     start,
  //     self.pos,
  //     (start_offset, self.current_offset()),
  //   ))
  // }

  /// Build an "unexpected literal" error that points at the character just
  /// read instead of the whole token prefix.
  fn unexpected_literal(&self, literal: &str) -> LexerError {
    LexerError::UnexpectedLiteral {
      literal: literal.into(),
      span: Span::new(
        self.pos,
        Position(self.pos.0, self.pos.1 + 1),
        (self.current_offset() - 1, self.current_offset()),
      ),
    }
  }

  fn create_token(
    literal: Literal, start: Position, end: Position, offsets: (usize, usize),
  ) -> Token {
    Token::new(literal, Span::new(start, end, offsets))
  }

  #[inline]
  fn advance(&mut self) -> Option<(&'lex str, usize)> {
    self.map.advance()
  }

  #[inline]
  fn back(&mut self) {
    self.map.back();
  }

  #[inline]
  fn current_offset(&self) -> usize {
    self.map.get_offset()
  }

  #[inline]
  fn peek(&self) -> Option<&'lex str> {
    self.map.peek()
  }

  #[inline]
  fn consume(&mut self) {
    self.map.consume();
  }

  #[allow(dead_code)]
  fn is_one(&self) -> bool {
    if let Some(p) = self.peek()
      && (p != " "
        && p != "\n"
        && p != "\r"
        && p != "\t"
        && p != "#"
        && p != ","
        && p != ";"
        && p != "-"
        && p != "@"
        && p != "["
        && p != "{"
        && p != "("
        && p != "]"
        && p != "}"
        && p != ")"
        && p != "=")
    {
      false
    } else {
      true
    }
  }

  fn skipping_advance(&mut self) -> Option<(&'lex str, usize)> {
    while let Some((s, offset)) = self.map.advance() {
      if s == " " || s == "\t" {
        self.pos.add_column();
        continue;
      } else if s == "\r" {
        // A CRLF pair is one line break, while a lone CR is a line break too:
        // a file using bare-CR line endings keeps working line numbers.
        if let Some(n) = self.peek()
          && n == "\n"
        {
          self.consume();
        }
        self.pos.add_line_by(1);
        continue;
      } else if s == "\n" {
        self.pos.add_line_by(1);
        continue;
      } else {
        return Some((s, offset));
      }
    }

    None
  }

  fn is_digital(&self, s: &'lex str) -> bool {
    s == "0"
      || s == "1"
      || s == "2"
      || s == "3"
      || s == "4"
      || s == "5"
      || s == "6"
      || s == "7"
      || s == "8"
      || s == "9"
  }

  /// Check whether a keyword (`true`/`false`/`void`) is followed by a boundary.
  ///
  /// A keyword is only recognized when the next character terminates it: one of
  /// the structural tokens ` ` `\t` `\r` `\n` `#` `;` `,` `]` `}` `)` `=`, or
  /// the end of input. Anything else (e.g. a letter in `truefoo`) means the
  /// token is not a keyword and falls back to a raw string.
  fn is_keyword_boundary(&self) -> bool {
    match self.peek() {
      None => true,
      Some(p) => {
        p == " "
          || p == "\t"
          || p == "\r"
          || p == "\n"
          || p == "#"
          || p == ";"
          || p == ","
          || p == "]"
          || p == "}"
          || p == ")"
          || p == "="
      },
    }
  }
}
