use marquage_lib::{
  Map,
  data::Value,
  from_str,
  generate::{
    Generator,
    generators::{CompactGenerator, PrettyConfig, PrettyGenerator},
  },
};

fn object(source: &str) -> Map {
  from_str::<Map>(source).expect("source parses as an object")
}

fn complex_object() -> Map {
  Map::from_iter([
    ("plain".to_string(), Value::QuotedString("hello".to_string())),
    (
      "escapes".to_string(),
      Value::QuotedString("quote \" slash \\ tab \t newline \n cr \r".to_string()),
    ),
    ("unicode".to_string(), Value::QuotedString("你好 🌍".to_string())),
    ("void".to_string(), Value::Void),
    ("true".to_string(), Value::Boolean(true)),
    ("negative".to_string(), Value::SignedIntegerNumber(-7)),
    ("float".to_string(), Value::FloatNumber(-1.5)),
    (
      "nested".to_string(),
      Value::Object(Map::from_iter([(
        "items".to_string(),
        Value::Array(vec![
          Value::RawString("raw".to_string()),
          Value::UnsignedIntegerNumber(3),
          Value::Object(Map::new()),
        ]),
      )])),
    ),
  ])
}

fn keys_needing_quotes() -> Map {
  Map::from_iter([
    ("weird key".to_string(), Value::UnsignedIntegerNumber(1)),
    ("quote\"key".to_string(), Value::UnsignedIntegerNumber(2)),
    ("back\\slash".to_string(), Value::UnsignedIntegerNumber(3)),
    ("line\nbreak".to_string(), Value::UnsignedIntegerNumber(4)),
    ("true".to_string(), Value::UnsignedIntegerNumber(5)),
    ("1abc".to_string(), Value::UnsignedIntegerNumber(6)),
    (String::new(), Value::UnsignedIntegerNumber(7)),
  ])
}

#[test]
fn quoted_string_escapes_are_decoded() {
  let map = object(r#"a = "quote \" slash \\ tab \t newline \n cr \r";"#);
  assert_eq!(
    map.get("a"),
    Some(&Value::QuotedString("quote \" slash \\ tab \t newline \n cr \r".to_string()))
  );
}

#[test]
fn generators_round_trip_complex_objects() {
  let original = complex_object();

  let compact = CompactGenerator::create().generate(original.clone());
  assert_eq!(object(&compact), original);

  let pretty = PrettyGenerator::create(PrettyConfig::default()).generate(original.clone());
  assert_eq!(object(&pretty), original);
}

#[test]
fn generators_quote_keys_that_are_not_raw_strings() {
  let original = keys_needing_quotes();

  let compact = CompactGenerator::create().generate(original.clone());
  assert_eq!(object(&compact), original);

  let pretty = PrettyGenerator::create(PrettyConfig::default()).generate(original.clone());
  assert_eq!(object(&pretty), original);
}

#[test]
fn bare_keys_stay_unquoted_in_generated_output() {
  let map = Map::from_iter([("echo".to_string(), Value::QuotedString("!".to_string()))]);
  let compact = CompactGenerator::create().generate(map);
  assert_eq!(compact, "echo=\"!\";");
}
