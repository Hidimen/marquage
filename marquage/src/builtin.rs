//! Built-in function calls, expanded before lexing.
//!
//! A built-in call starts with `@`, for example `@include("PATH")`. Calls are
//! expanded textually: the call is replaced by the result of the built-in
//! function and the expanded source is then fed to the lexer and parser.
//!
//! Because this is a textual expansion, calls are ignored inside comments and
//! quoted strings. A bare `@name` without `(` is not a call and remains an
//! ordinary raw string.

use std::{
  fmt::Display,
  fs, io,
  path::{Path, PathBuf},
};

use crate::parse::{Span, diagnostic, position::Position};

/// How deeply `@include` calls may be nested.
const MAX_INCLUDE_DEPTH: usize = 128;

/// An error produced while expanding built-in function calls.
#[derive(Debug)]
pub struct BuiltinError {
  kind: BuiltinErrorKind,
  span: Span,
}

#[derive(Debug)]
enum BuiltinErrorKind {
  UnknownFunction(String),
  InvalidArguments { function: String, message: String },
  Io { path: String, source: io::Error },
  CircularInclude(String),
  NestingTooDeep(usize),
  InIncludedFile { path: String, cause: Box<BuiltinError> },
}

impl BuiltinError {
  fn new(kind: BuiltinErrorKind, span: Span) -> Self {
    Self { kind, span }
  }

  /// The problem, without position information.
  pub fn message(&self) -> String {
    match &self.kind {
      BuiltinErrorKind::UnknownFunction(name) => {
        format!("unknown built-in function `{name}`")
      },
      BuiltinErrorKind::InvalidArguments { function, message } => {
        format!("invalid arguments to built-in function `{function}`: {message}")
      },
      BuiltinErrorKind::Io { path, source } => {
        format!("cannot read included file `{path}`: {source}")
      },
      BuiltinErrorKind::CircularInclude(path) => {
        format!("circular include of `{path}`")
      },
      BuiltinErrorKind::NestingTooDeep(limit) => {
        format!("includes cannot be nested deeper than {limit}")
      },
      BuiltinErrorKind::InIncludedFile { path, cause } => {
        format!(
          "{} (in included file `{path}` at line {}, column {})",
          cause.message(),
          cause.span.start.0,
          cause.span.start.1
        )
      },
    }
  }

  /// A short label shown under the caret of a rendered diagnostic.
  pub fn label(&self) -> &'static str {
    match &self.kind {
      BuiltinErrorKind::UnknownFunction(_) => "unknown built-in function",
      BuiltinErrorKind::InvalidArguments { .. } => "invalid built-in call",
      BuiltinErrorKind::Io { .. } => "cannot include file",
      BuiltinErrorKind::CircularInclude(_) => "circular include",
      BuiltinErrorKind::NestingTooDeep(_) => "include nesting too deep",
      BuiltinErrorKind::InIncludedFile { .. } => "error in included file",
    }
  }

  /// The source range this error refers to.
  pub fn span(&self) -> Span {
    self.span
  }

  /// Render this error against `source`, the text in which the failing call
  /// appears, in the same style as parse errors.
  pub fn report(&self, source: &str) -> String {
    diagnostic::render(source, Some(self.span), &self.message(), self.label())
  }
}

impl Display for BuiltinError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let message = self.message();
    let mut chars = message.chars();
    let capitalized: String = match chars.next() {
      Some(first) => first.to_uppercase().chain(chars).collect(),
      None => String::new(),
    };
    write!(
      f,
      "{capitalized} in line {line}, column {column}",
      line = self.span.start.0,
      column = self.span.start.1
    )
  }
}

impl std::error::Error for BuiltinError {}

/// Expand every built-in call in `source`.
///
/// `base_dir` is used to resolve relative paths; `root` is the path of the
/// source file (when known), used to detect an include cycle back to the entry
/// file.
pub(crate) fn expand_source(
  source: &str, base_dir: Option<&Path>, root: Option<&Path>,
) -> Result<String, BuiltinError> {
  let mut stack = Vec::new();
  if let Some(root) = root
    && let Ok(canonical) = fs::canonicalize(root)
  {
    stack.push(canonical);
  }
  let base_dir =
    base_dir.filter(|dir| !dir.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
  expand_with_base(source, base_dir, &mut stack)
}

fn expand_with_base(
  source: &str, base_dir: &Path, stack: &mut Vec<PathBuf>,
) -> Result<String, BuiltinError> {
  let mut cursor = Cursor::new(source);
  let mut output = String::new();
  let mut last_emit = 0;

  while let Some(ch) = cursor.peek() {
    match ch {
      '#' => {
        cursor.skip_comment();
      },
      '"' => {
        cursor.skip_quoted_string();
      },
      '@' if cursor.is_call_boundary() && find_call_header(source, cursor.offset).is_some() => {
        let start_offset = cursor.offset;
        let start_pos = cursor.pos;
        let (name_end, paren_offset) =
          find_call_header(source, cursor.offset).expect("call header was just detected");
        let name = source[cursor.offset + 1..name_end].to_string();

        // Consume `@name` and the whitespace before `(`.
        while cursor.offset < paren_offset {
          cursor.bump();
        }
        debug_assert_eq!(cursor.peek(), Some('('));

        let args = match parse_arguments(&mut cursor, &name, start_pos) {
          Ok(args) => args,
          Err((message, span)) => {
            return Err(BuiltinError::new(
              BuiltinErrorKind::InvalidArguments { function: name, message },
              span,
            ));
          },
        };
        let end_pos = cursor.pos;
        let span = Span::new(start_pos, end_pos);

        let replacement = match name.as_str() {
          "include" => {
            if args.len() != 1 {
              return Err(BuiltinError::new(
                BuiltinErrorKind::InvalidArguments {
                  function: name,
                  message: format!("expected exactly 1 argument, found {}", args.len()),
                },
                span,
              ));
            }
            include_file(&args[0], base_dir, stack, span)?
          },
          _ => {
            return Err(BuiltinError::new(BuiltinErrorKind::UnknownFunction(name), span));
          },
        };

        output.push_str(&source[last_emit..start_offset]);
        output.push_str(&replacement);
        last_emit = cursor.offset;
      },
      _ => {
        cursor.bump();
      },
    }
  }

  output.push_str(&source[last_emit..]);
  Ok(output)
}

fn include_file(
  path: &str, base_dir: &Path, stack: &mut Vec<PathBuf>, span: Span,
) -> Result<String, BuiltinError> {
  if stack.len() >= MAX_INCLUDE_DEPTH {
    return Err(BuiltinError::new(BuiltinErrorKind::NestingTooDeep(MAX_INCLUDE_DEPTH), span));
  }

  let requested = Path::new(path);
  let resolved =
    if requested.is_absolute() { requested.to_path_buf() } else { base_dir.join(requested) };
  let display = resolved.display().to_string();

  let canonical = fs::canonicalize(&resolved).map_err(|source| {
    BuiltinError::new(BuiltinErrorKind::Io { path: display.clone(), source }, span)
  })?;
  if stack.contains(&canonical) {
    return Err(BuiltinError::new(
      BuiltinErrorKind::CircularInclude(canonical.display().to_string()),
      span,
    ));
  }

  let content = fs::read_to_string(&resolved).map_err(|source| {
    BuiltinError::new(BuiltinErrorKind::Io { path: display.clone(), source }, span)
  })?;

  stack.push(canonical);
  let nested_base =
    resolved.parent().filter(|dir| !dir.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
  let expanded = expand_with_base(&content, nested_base, stack);
  stack.pop();

  expanded.map_err(|cause| {
    BuiltinError::new(
      BuiltinErrorKind::InIncludedFile { path: display, cause: Box::new(cause) },
      span,
    )
  })
}

/// If `offset` points at `@`, find the identifier end and the offset of `(`.
///
/// Returns `None` when the text is an ordinary raw string such as `@name`,
/// i.e. when no identifier or no `(` follows it.
fn find_call_header(source: &str, offset: usize) -> Option<(usize, usize)> {
  let rest = &source[offset + 1..];
  let bytes = rest.as_bytes();
  let first = *bytes.first()?;
  if !(first.is_ascii_alphabetic() || first == b'_') {
    return None;
  }
  let mut index = 1;
  while index < bytes.len() && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_') {
    index += 1;
  }
  let name_end = offset + 1 + index;
  let mut cursor = index;
  while cursor < bytes.len() && matches!(bytes[cursor], b' ' | b'\t' | b'\r' | b'\n') {
    cursor += 1;
  }
  if bytes.get(cursor) == Some(&b'(') { Some((name_end, offset + 1 + cursor)) } else { None }
}

fn parse_arguments(
  cursor: &mut Cursor, function: &str, start: Position,
) -> Result<Vec<String>, (String, Span)> {
  debug_assert_eq!(cursor.peek(), Some('('));
  cursor.bump(); // `(`
  let mut args = Vec::new();
  cursor.skip_whitespace();

  if cursor.peek() == Some(')') {
    cursor.bump();
    return Ok(args);
  }

  loop {
    cursor.skip_whitespace();
    let Some(ch) = cursor.peek() else {
      return Err((
        "unexpected end of input while parsing arguments".to_string(),
        Span::new(start, cursor.pos),
      ));
    };

    if ch == '"' {
      match parse_quoted_argument(cursor) {
        Ok(arg) => args.push(arg),
        Err((message, end)) => return Err((message, Span::new(start, end))),
      }
    } else if matches!(ch, ',' | ')') {
      return Err((format!("expected an argument for `{function}`"), Span::new(start, cursor.pos)));
    } else {
      let arg_start = cursor.offset;
      while let Some(ch) = cursor.peek() {
        if ch.is_whitespace() || matches!(ch, ',' | ')' | '#' | ';' | ']' | '}' | '=') {
          break;
        }
        if matches!(ch, '[' | '{' | '(' | '"') {
          return Err((format!("unexpected `{ch}` in argument"), Span::new(start, cursor.pos)));
        }
        cursor.bump();
      }
      if cursor.offset == arg_start {
        return Err((
          format!("expected an argument for `{function}`"),
          Span::new(start, cursor.pos),
        ));
      }
      args.push(cursor.source()[arg_start..cursor.offset].to_string());
    }

    cursor.skip_whitespace();
    match cursor.peek() {
      Some(',') => {
        cursor.bump();
      },
      Some(')') => {
        cursor.bump();
        return Ok(args);
      },
      Some(_) => {
        return Err((
          "expected `,` or `)` after argument".to_string(),
          Span::new(start, cursor.pos),
        ));
      },
      None => {
        return Err((
          "unexpected end of input while parsing arguments".to_string(),
          Span::new(start, cursor.pos),
        ));
      },
    }
  }
}

fn parse_quoted_argument(cursor: &mut Cursor) -> Result<String, (String, Position)> {
  cursor.bump(); // opening quote
  let mut buffer = String::new();
  loop {
    match cursor.peek() {
      None => return Err(("unterminated string in argument".to_string(), cursor.pos)),
      Some('"') => {
        cursor.bump();
        return Ok(buffer);
      },
      Some('\r' | '\n') => {
        return Err(("newline in argument string".to_string(), cursor.pos));
      },
      Some('\\') => {
        cursor.bump();
        let Some(escape) = cursor.peek() else {
          return Err(("unterminated escape in argument".to_string(), cursor.pos));
        };
        let decoded = match escape {
          'n' => '\n',
          'r' => '\r',
          't' => '\t',
          '"' => '"',
          '\\' => '\\',
          _ => return Err((format!("undefined escape `\\{escape}`"), cursor.pos)),
        };
        cursor.bump();
        buffer.push(decoded);
      },
      Some(_) => {
        buffer.push(cursor.bump().expect("peeked a character"));
      },
    }
  }
}

#[derive(Clone, Copy)]
struct Cursor<'src> {
  src: &'src str,
  offset: usize,
  pos: Position,
}

impl<'src> Cursor<'src> {
  fn new(src: &'src str) -> Self {
    Self { src, offset: 0, pos: Position::start() }
  }

  fn source(&self) -> &'src str {
    self.src
  }

  fn peek(&self) -> Option<char> {
    self.src[self.offset..].chars().next()
  }

  fn bump(&mut self) -> Option<char> {
    let ch = self.peek()?;
    if ch == '\r' {
      self.offset += 1;
      if self.src[self.offset..].starts_with('\n') {
        self.offset += 1;
      }
      self.pos.add_line_by(1);
      return Some(ch);
    }
    if ch == '\n' {
      self.offset += 1;
      self.pos.add_line_by(1);
      return Some(ch);
    }
    self.offset += ch.len_utf8();
    self.pos.add_column();
    Some(ch)
  }

  fn skip_whitespace(&mut self) {
    while matches!(self.peek(), Some(' ' | '\t' | '\r' | '\n')) {
      self.bump();
    }
  }

  fn skip_comment(&mut self) {
    while let Some(ch) = self.peek() {
      if ch == '\r' || ch == '\n' {
        break;
      }
      self.bump();
    }
  }

  fn skip_quoted_string(&mut self) {
    self.bump(); // opening quote
    while let Some(ch) = self.peek() {
      match ch {
        '"' => {
          self.bump();
          return;
        },
        '\\' => {
          self.bump();
          if self.peek().is_some() {
            self.bump();
          }
        },
        _ => {
          self.bump();
        },
      }
    }
  }

  /// Whether `@` at this offset starts a token rather than sitting inside an
  /// identifier or raw string.
  fn is_call_boundary(&self) -> bool {
    if self.offset == 0 {
      return true;
    }
    let previous = self.src[..self.offset].chars().next_back().expect("non-empty prefix");
    previous.is_whitespace() || matches!(previous, '{' | '[' | '(' | ',' | ';' | '=')
  }
}
