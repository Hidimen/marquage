use std::{
  fs,
  path::PathBuf,
  sync::atomic::{AtomicU64, Ordering},
};

use marquage::{data::Value, from_file, from_str};

struct TempDir(PathBuf);

impl TempDir {
  fn new(name: &str) -> Self {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
      "marquage-builtin-{}-{}-{}",
      std::process::id(),
      name,
      NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    Self(dir)
  }

  fn write(&self, relative: &str, content: &str) -> PathBuf {
    let path = self.0.join(relative);
    if let Some(parent) = path.parent() {
      fs::create_dir_all(parent).unwrap();
    }
    fs::write(&path, content).unwrap();
    path
  }
}

impl Drop for TempDir {
  fn drop(&mut self) {
    let _ = fs::remove_dir_all(&self.0);
  }
}

fn object(value: Value) -> marquage::Map {
  value.as_object_ref().cloned().unwrap()
}

#[test]
fn include_splices_file_content_at_top_level() {
  let dir = TempDir::new("top");
  dir.write("base.mq", "name = \"Alice\";\n");
  let main = dir.write("main.mq", "@include(\"base.mq\")\nage = 20;\n");

  let value: Value = from_file(&main).unwrap();
  let map = object(value);
  assert_eq!(map.get("name"), Some(&Value::QuotedString("Alice".into())));
  assert_eq!(map.get("age"), Some(&Value::UnsignedIntegerNumber(20)));
}

#[test]
fn include_resolves_paths_relative_to_the_including_file() {
  let dir = TempDir::new("relative");
  dir.write("sub/leaf.mq", "leaf = true;\n");
  dir.write("sub/child.mq", "@include(\"leaf.mq\")\nchild = 1;\n");
  let main = dir.write("main.mq", "@include(\"sub/child.mq\")\nmain = 2;\n");

  let map = object(from_file::<Value, _>(&main).unwrap());
  assert_eq!(map.get("leaf"), Some(&Value::Boolean(true)));
  assert_eq!(map.get("child"), Some(&Value::UnsignedIntegerNumber(1)));
  assert_eq!(map.get("main"), Some(&Value::UnsignedIntegerNumber(2)));
}

#[test]
fn include_works_inside_objects_and_arrays() {
  let dir = TempDir::new("nested");
  dir.write("field.mq", "x = 1;\n");
  dir.write("items.mq", "1, 2, 3");
  let main =
    dir.write("main.mq", "obj = {\n@include(\"field.mq\")\n}\narr = [@include(\"items.mq\")];\n");

  let map = object(from_file::<Value, _>(&main).unwrap());
  let obj = map.get("obj").unwrap().as_object_ref().unwrap();
  assert_eq!(obj.get("x"), Some(&Value::UnsignedIntegerNumber(1)));
  assert_eq!(
    map.get("arr"),
    Some(&Value::Array(vec![
      Value::UnsignedIntegerNumber(1),
      Value::UnsignedIntegerNumber(2),
      Value::UnsignedIntegerNumber(3),
    ]))
  );
}

#[test]
fn include_accepts_absolute_paths_from_str() {
  let dir = TempDir::new("absolute");
  let leaf = dir.write("leaf.mq", "answer = 42;\n");
  let source = format!("@include(\"{}\")\n", leaf.display());
  let map = object(from_str::<Value>(&source).unwrap());
  assert_eq!(map.get("answer"), Some(&Value::UnsignedIntegerNumber(42)));
}

#[test]
fn include_is_ignored_in_comments_and_quoted_strings() {
  let source = r###"
# @include("does-not-exist.mq")
s = "@include(\"also-missing.mq\")";
"###;
  let map = object(from_str::<Value>(source).unwrap());
  assert_eq!(map.get("s"), Some(&Value::QuotedString("@include(\"also-missing.mq\")".into())));
}

#[test]
fn bare_at_name_remains_a_raw_string() {
  let map = object(from_str::<Value>("a = @name;").unwrap());
  assert_eq!(map.get("a"), Some(&Value::RawString("@name".into())));
}

#[test]
fn unquoted_argument_is_accepted() {
  let dir = TempDir::new("raw-arg");
  dir.write("leaf.mq", "a = 1;\n");
  let main = dir.write("main.mq", "@include(leaf.mq)\n");
  let map = object(from_file::<Value, _>(&main).unwrap());
  assert_eq!(map.get("a"), Some(&Value::UnsignedIntegerNumber(1)));
}

#[test]
fn unknown_builtin_is_an_error() {
  let source = "@nope(\"x\")\n";
  let err = from_str::<Value>(source).unwrap_err();
  let report = err.report(source);
  assert!(report.contains("unknown built-in function `nope`"), "{report}");
  assert!(report.contains("^"), "{report}");
}

#[test]
fn missing_included_file_reports_its_call_site() {
  let source = "ok = 1;\n@include(\"definitely-missing-marquage-file.mq\")\n";
  let err = from_str::<Value>(source).unwrap_err();
  let report = err.report(source);
  assert!(report.contains("cannot read included file"), "{report}");
  assert!(report.contains("--> 2:1"), "{report}");
}

#[test]
fn malformed_call_is_an_error() {
  for source in ["@include(\"unterminated", "@include()", "@include(\"a\", \"b\")"] {
    let err = from_str::<Value>(source).unwrap_err();
    let report = err.report(source);
    assert!(report.contains("invalid arguments"), "{source:?}: {report}");
  }
}

#[test]
fn circular_include_is_reported() {
  let dir = TempDir::new("cycle");
  dir.write("a.mq", "@include(\"b.mq\")\n");
  dir.write("b.mq", "@include(\"a.mq\")\n");
  let main = dir.write("main.mq", "@include(\"a.mq\")\n");

  let err = from_file::<Value, _>(&main).unwrap_err();
  let report = err.report("@include(\"a.mq\")\n");
  assert!(report.contains("circular include"), "{report}");
}

#[test]
fn error_inside_included_file_mentions_that_file() {
  let dir = TempDir::new("nested-error");
  dir.write("bad.mq", "@include(\"missing.mq\")\n");
  let main = dir.write("main.mq", "@include(\"bad.mq\")\n");

  let err = from_file::<Value, _>(&main).unwrap_err();
  let report = err.report("@include(\"bad.mq\")\n");
  assert!(report.contains("cannot read included file"), "{report}");
  assert!(report.contains("bad.mq"), "{report}");
}
