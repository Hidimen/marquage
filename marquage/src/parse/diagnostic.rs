//! Render parse errors as source snippets, in a style close to `rustc`.
//!
//! ```text
//! error: expect a value, but found ;
//!  --> 1:5
//!   |
//! 1 | a = ;
//!   |     ^ expected a value
//! ```
use crate::parse::{
  error::{LexerError, ParserError},
  span::Span,
};

impl ParserError {
  /// Render this error against `source`, the text it was parsed from.
  ///
  /// The output contains the message, the position and the offending line with
  /// a caret underlining the token the error refers to.
  pub fn report(&self, source: &str) -> String {
    render(source, self.span(), &self.message(), self.label())
  }
}

impl LexerError {
  /// Render this error against `source`, the text it was lexed from.
  ///
  /// See [`ParserError::report`] for the output format.
  pub fn report(&self, source: &str) -> String {
    render(source, self.span(), &self.message(), self.label())
  }
}

/// Render one diagnostic.
pub(crate) fn render(source: &str, span: Option<Span>, message: &str, label: &str) -> String {
  let Some(span) = span else {
    return format!("error: {message}\n");
  };

  let lines = split_lines(source);
  let mut line_no = span.start.0.max(1);
  let mut column = span.start.1.max(1);
  if line_no > lines.len() {
    line_no = lines.len();
    column = lines[line_no - 1].chars().count() + 1;
  } else if lines[line_no - 1].is_empty() && line_no > 1 {
    // An end-of-input error points at the empty line after the last line
    // break; showing the end of the previous line reads better.
    line_no -= 1;
    column = lines[line_no - 1].chars().count() + 1;
  }

  let text = lines[line_no - 1];
  let prefix = column.saturating_sub(1);
  let caret_start = visual_width(text.chars().take(prefix));
  let caret_width = if span.end.0 > span.start.0 {
    visual_width(text.chars().skip(prefix))
  } else {
    visual_width(text.chars().skip(prefix).take(span.end.1.saturating_sub(column)))
  }
  .max(1);

  let gutter = line_no.to_string().len();
  let pad = " ".repeat(gutter);
  let bar = " ".repeat(gutter + 1);
  let mut output = String::new();
  output.push_str(&format!("error: {message}\n"));
  output.push_str(&format!("{pad}--> {line_no}:{column}\n"));
  output.push_str(&format!("{bar}|\n"));
  output.push_str(&format!("{line_no:>gutter$} | {}\n", text.replace('\t', "    ")));
  output.push_str(&format!(
    "{bar}| {}{} {label}\n",
    " ".repeat(caret_start),
    "^".repeat(caret_width)
  ));
  output
}

/// Split into lines the same way the lexer counts them: CRLF is one line break,
/// a lone CR and a lone LF are line breaks too.
fn split_lines(source: &str) -> Vec<&str> {
  let bytes = source.as_bytes();
  let mut lines = Vec::new();
  let mut start = 0;
  let mut index = 0;
  while index < bytes.len() {
    match bytes[index] {
      b'\r' => {
        lines.push(&source[start..index]);
        index += if bytes.get(index + 1) == Some(&b'\n') { 2 } else { 1 };
        start = index;
      },
      b'\n' => {
        lines.push(&source[start..index]);
        index += 1;
        start = index;
      },
      _ => index += 1,
    }
  }
  lines.push(&source[start..]);
  lines
}

/// Displayed width of characters, expanding tabs to four spaces.
fn visual_width(chars: impl Iterator<Item = char>) -> usize {
  chars.map(|c| if c == '\t' { 4 } else { 1 }).sum()
}

#[cfg(test)]
mod tests {
  use crate::parse::{Lexer, Parser};

  fn report(source: &str) -> String {
    match Parser::new(Lexer::new(source)).parse() {
      Ok(_) => panic!("{source:?} should fail"),
      Err(error) => error.report(source),
    }
  }

  #[test]
  fn renders_message_position_and_caret() {
    assert_eq!(
      report("a = ;"),
      "\
error: expect a value, but found ;
 --> 1:5
  |
1 | a = ;
  |     ^ expected a value
"
    );
  }

  #[test]
  fn renders_end_of_input_at_the_end_of_the_last_line() {
    assert_eq!(
      report("a = 1"),
      "\
error: expect a semicolon, but found <end of input>
 --> 1:6
  |
1 | a = 1
  |      ^ expected `;`
"
    );
  }

  #[test]
  fn aligns_the_gutter_for_multi_digit_line_numbers() {
    let source = format!("{}a = ;", "\n".repeat(11));
    let rendered = report(&source);
    assert!(rendered.contains("  --> 12:5\n"), "{rendered}");
    assert!(rendered.contains("12 | a = ;\n"), "{rendered}");
    assert!(rendered.contains("   |     ^ expected a value\n"), "{rendered}");
  }

  #[test]
  fn expands_tabs_when_aligning_the_caret() {
    let rendered = report("\ta = ;");
    assert!(rendered.contains("1 |     a = ;\n"), "{rendered}");
    assert!(rendered.contains("  |         ^ expected a value\n"), "{rendered}");
  }
}
