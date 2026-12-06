use marquage_lib::{Map, Parseable, data::Value, from_str};

fn object(src: &str) -> Map {
  from_str::<Value>(src).unwrap().as_object_ref().cloned().unwrap()
}

/// Malformed or out-of-range number literals used to reach `unwrap` and panic.
/// They must be reported as lexical errors instead.
#[test]
fn malformed_numbers_are_errors_not_panics() {
  for src in ["a = -;", "a = - ;", "a = 4294967296;", "a = -2147483649;"] {
    let res = std::panic::catch_unwind(|| from_str::<Value>(src));
    let err = res.unwrap_or_else(|_| panic!("{src:?} panicked"));
    assert!(err.is_err(), "{src:?} should be an error");
    assert!(format!("{}", err.unwrap_err()).contains("Invalid number"), "{src:?}");
  }
}

/// Comments used to be lexed by recursing once per comment line, so a file made
/// of comment lines overflowed the stack.
#[test]
fn many_comments_do_not_overflow_the_stack() {
  let mut src = String::new();
  for _ in 0..100_000 {
    src.push_str("# filler comment\n");
  }
  src.push_str("a = 1;");
  assert_eq!(object(&src).get("a"), Some(&Value::UnsignedIntegerNumber(1)));
}

/// The parser is recursive, so nesting is capped instead of exhausting the
/// stack.
#[test]
fn deep_nesting_is_reported_not_overflowed() {
  let mut src = String::from("a = ");
  src.push_str(&"[".repeat(100_000));
  src.push_str(&"]".repeat(100_000));
  src.push(';');
  let err = from_str::<Value>(&src).unwrap_err();
  assert!(format!("{err}").contains("nested deeper than 256"), "{err}");

  let mut ok = String::from("a = ");
  ok.push_str(&"[".repeat(200));
  ok.push_str(&"]".repeat(200));
  ok.push(';');
  assert!(from_str::<Value>(&ok).is_ok());
}

/// A fractional part requires digits on both sides of the dot, so these stay
/// raw strings instead of the negative form becoming a float.
#[test]
fn dots_require_digits_on_both_sides() {
  assert_eq!(object("a = -.5;").get("a"), Some(&Value::RawString("-.5".into())));
  assert_eq!(object("a = .5;").get("a"), Some(&Value::RawString(".5".into())));
  assert_eq!(object("a = -0.;").get("a"), Some(&Value::RawString("-0.".into())));
  assert_eq!(object("a = 1.5;").get("a"), Some(&Value::FloatNumber(1.5)));
  assert_eq!(object("a = -1.5;").get("a"), Some(&Value::FloatNumber(-1.5)));
  assert_eq!(object("a = 1.abc;").get("a"), Some(&Value::RawString("1.abc".into())));
}

/// A tab separates tokens exactly like a space; it used to be swallowed into the
/// preceding key, number or raw string.
#[test]
fn tab_is_a_token_boundary() {
  assert_eq!(object("a\t=\t1\t;").get("a"), Some(&Value::UnsignedIntegerNumber(1)));
  assert_eq!(object("a = true\t;").get("a"), Some(&Value::Boolean(true)));
  assert_eq!(object("a = 1\t;").get("a"), Some(&Value::UnsignedIntegerNumber(1)));
  // A tab now separates tokens, so these are two tokens and the `;` is missing.
  assert!(from_str::<Value>("a = foo\tbar;").is_err());
}

/// Comments end at CR or LF, so bare-CR files are not swallowed by a comment and
/// line numbers stay correct.
#[test]
fn comments_end_at_cr_or_lf() {
  assert_eq!(object("# comment\ra = 1;\r").get("a"), Some(&Value::UnsignedIntegerNumber(1)));
  assert_eq!(object("# comment\r\na = 1;\r\n").get("a"), Some(&Value::UnsignedIntegerNumber(1)));
  let err = from_str::<Value>("# comment\rb = ;\r").unwrap_err();
  assert!(format!("{err}").contains("line 2"), "{err}");
}

/// `ExpectValue` used to print "Expect a key", and an unterminated quoted string
/// used to be reported without any position.
#[test]
fn error_messages_are_correct() {
  let err = from_str::<Value>("a = ;").unwrap_err();
  assert!(format!("{err}").contains("Expect a value"), "{err}");

  let err = from_str::<Value>("a = \"unterminated").unwrap_err();
  assert!(format!("{err}").contains("line 1, column 5"), "{err}");
}

/// Each escape sequence covers two columns; the backslash used to be missed, so
/// every following column was off by one.
#[test]
fn escape_sequences_keep_columns_in_sync() {
  let err = from_str::<Value>("a = \"a\\nb\"; b = ;").unwrap_err();
  assert!(format!("{err}").contains("column 17"), "{err}");
}

/// The assertion of `Map::with_capacity` used to be inverted.
#[test]
fn map_capacity_assertion_is_not_inverted() {
  assert!(Map::with_capacity(8).capacity() >= 8);
  assert!(std::panic::catch_unwind(|| Map::with_capacity(0)).is_err());
}

/// Narrow integer types used to truncate silently (`300_u8` became `44`).
#[test]
fn integer_casts_do_not_truncate() {
  assert!(<u8 as Parseable>::parse(Value::UnsignedIntegerNumber(300)).is_err());
  assert_eq!(<u8 as Parseable>::parse(Value::UnsignedIntegerNumber(44)).unwrap(), 44);
  assert!(<i8 as Parseable>::parse(Value::SignedIntegerNumber(300)).is_err());
  assert_eq!(Value::from(5_u64), Value::UnsignedIntegerNumber(5));
  let big = u64::from(u32::MAX) + 1;
  assert!(std::panic::catch_unwind(move || Value::from(big)).is_err());
}
