use marquage_lib::{data::Value, from_str};

/// `Error::report` is the public entry point: it renders the message, the
/// position and the offending line with a caret.
#[test]
fn report_shows_message_position_and_caret() {
  let source = "a = ;";
  let err = from_str::<Value>(source).unwrap_err();
  assert_eq!(
    err.report(source),
    "\
error: expect a value, but found ;
 --> 1:5
  |
1 | a = ;
  |     ^ expected a value
"
  );
}

/// CRLF sources are split like the lexer counts lines, so the rendered snippet
/// has no stray carriage return and the reported line is right.
#[test]
fn report_handles_crlf_sources() {
  let source = "a = 1;\r\nb = ;\r\n";
  let err = from_str::<Value>(source).unwrap_err();
  assert_eq!(
    err.report(source),
    "\
error: expect a value, but found ;
 --> 2:5
  |
2 | b = ;
  |     ^ expected a value
"
  );
}

/// A lexical error inside a quoted string underlines the escape sequence only.
#[test]
fn report_underlines_the_escape_sequence() {
  let source = "a = \"x\\q\";";
  let err = from_str::<Value>(source).unwrap_err();
  assert_eq!(
    err.report(source),
    "\
error: undefined escape
 --> 1:7
  |
1 | a = \"x\\q\";
  |       ^^ undefined escape
"
  );
}

/// Missing tokens at the end of input point at the end of the last line.
#[test]
fn report_points_at_the_end_of_input() {
  let source = "a = 1";
  let err = from_str::<Value>(source).unwrap_err();
  assert!(err.report(source).contains(" --> 1:6\n"), "{}", err.report(source));
}

/// Errors without a source range fall back to a single `error:` line.
#[test]
fn report_without_span_is_one_line() {
  let source = "a = 1;";
  let err = from_str::<u8>(source).unwrap_err();
  assert_eq!(err.report(source), "error: Incompatible type\n");
}

/// `ParserError::report` is usable without going through `Error`.
#[test]
fn parser_error_reports_directly() {
  use marquage_lib::parse::{Lexer, Parser};

  let source = "a = ;";
  let err = Parser::new(Lexer::new(source)).parse().unwrap_err();
  assert!(err.report(source).starts_with("error: expect a value"), "{}", err.report(source));
}
