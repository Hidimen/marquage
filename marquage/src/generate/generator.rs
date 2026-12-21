use crate::{Map, data::Value};

/// A type that renders a document (an object body) as a string.
pub trait Generator {
  /// Render `v` as a Marquage document.
  fn generate(self, v: Map) -> String;
}

/// Shared writer used by the built-in generators.
pub(crate) struct Writer<C: super::Config> {
  config: C,
  output: String,
}

impl<C: super::Config> Writer<C> {
  pub(crate) fn new(config: C) -> Self {
    Self { config, output: String::new() }
  }

  pub(crate) fn into_string(self) -> String {
    self.output
  }

  pub(crate) fn write_object(&mut self, map: Map, layer: usize) {
    let nested = layer != 0;
    if nested {
      self.output.push('{');
    }
    self.write_block_break(self.config.newline_in_object(), self.config.object_space());

    for (key, value) in map {
      if self.config.newline_in_object() {
        self.write_indent(layer);
      }
      if is_bare_key(&key) {
        self.output.push_str(&key);
      } else {
        self.write_quoted_string(&key);
      }
      self.write_spaces(self.config.equal_space());
      self.output.push('=');
      self.write_spaces(self.config.equal_space());
      self.write_value(value, layer, true);
      self.write_block_break(self.config.newline_in_object(), self.config.object_space());
    }

    if nested {
      if self.config.newline_in_object() {
        self.write_indent(layer - 1);
      }
      self.output.push('}');
    }
  }

  fn write_array(&mut self, values: Vec<Value>, layer: usize) {
    self.output.push('[');
    self.write_block_break(self.config.newline_in_array(), self.config.array_space());

    let len = values.len();
    for (index, value) in values.into_iter().enumerate() {
      if self.config.newline_in_array() {
        self.write_indent(layer);
      }
      self.write_value(value, layer, false);

      if index + 1 < len {
        self.output.push(',');
        self.write_block_break(self.config.newline_in_array(), self.config.array_space());
      } else if self.config.trailing_comma() {
        self.output.push(',');
      }
    }

    if self.config.newline_in_array() {
      self.write_indent(layer - 1);
    } else {
      self.write_spaces(self.config.array_space());
    }
    self.output.push(']');
  }

  /// Write `value`; `in_object` adds the `;` terminator that object entries need
  /// unless the value is itself an object.
  fn write_value(&mut self, value: Value, layer: usize, in_object: bool) {
    let needs_semicolon = in_object && !matches!(value, Value::Object(_));
    match value {
      Value::Void => self.output.push_str("void"),
      Value::RawString(s) => self.output.push_str(&s),
      Value::QuotedString(s) => self.write_quoted_string(&s),
      Value::Boolean(b) => self.output.push_str(if b { "true" } else { "false" }),
      Value::FloatNumber(n) => self.output.push_str(&n.to_string()),
      Value::UnsignedIntegerNumber(n) => self.output.push_str(&n.to_string()),
      Value::SignedIntegerNumber(n) => self.output.push_str(&n.to_string()),
      Value::Object(map) => self.write_object(map, layer + 1),
      Value::Array(array) => self.write_array(array, layer + 1),
    }
    if needs_semicolon {
      self.output.push(';');
    }
  }

  fn write_quoted_string(&mut self, value: &str) {
    self.output.push('"');
    for ch in value.chars() {
      match ch {
        '\\' => self.output.push_str("\\\\"),
        '"' => self.output.push_str("\\\""),
        '\n' => self.output.push_str("\\n"),
        '\r' => self.output.push_str("\\r"),
        '\t' => self.output.push_str("\\t"),
        other => self.output.push(other),
      }
    }
    self.output.push('"');
  }

  fn write_block_break(&mut self, newline: bool, spaces: usize) {
    if newline {
      self.output.push('\n');
    } else {
      self.write_spaces(spaces);
    }
  }

  fn write_indent(&mut self, layer: usize) {
    self.write_spaces(self.config.indent() * layer);
  }

  fn write_spaces(&mut self, count: usize) {
    self.output.extend(std::iter::repeat_n(' ', count));
  }
}

/// Whether `key` can be written as a raw string without being re-lexed as a
/// keyword, number, or another token.
fn is_bare_key(key: &str) -> bool {
  if matches!(key, "" | "void" | "true" | "false") {
    return false;
  }

  let mut chars = key.chars();
  let Some(first) = chars.next() else {
    return false;
  };

  (first.is_ascii_alphabetic() || first == '_')
    && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.' | '/' | '@'))
}
