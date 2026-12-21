use crate::{
  Map,
  generate::generator::Writer,
  generate::{Generator, PrettyConfig},
};

/// A built-in generator that outputs a pretty format.
pub struct PrettyGenerator {
  config: PrettyConfig,
}

impl PrettyGenerator {
  /// Create a [PrettyGenerator] with the given config.
  pub fn create(config: PrettyConfig) -> Self {
    Self { config }
  }
}

impl Generator for PrettyGenerator {
  fn generate(self, v: Map) -> String {
    let mut writer = Writer::new(self.config);
    writer.write_object(v, 0);
    writer.into_string()
  }
}

/// A built-in generator that outputs a compact single-line format.
pub struct CompactGenerator {
  inner: PrettyGenerator,
}

impl CompactGenerator {
  /// Create a [CompactGenerator].
  pub fn create() -> Self {
    let config = PrettyConfig::new()
      .indent(0)
      .equal_space(0)
      .trailing_comma(false)
      .newline_in_array(false)
      .newline_in_object(false)
      .array_space(0)
      .object_space(0);
    Self { inner: PrettyGenerator::create(config) }
  }
}

impl Generator for CompactGenerator {
  fn generate(self, v: Map) -> String {
    self.inner.generate(v)
  }
}
