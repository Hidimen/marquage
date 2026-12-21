use marquage::{Generable, Generate, Map, Parse, data::Value, from_str};

/// The `#[marquage(rest)]` field collects every key not consumed by the other
/// fields.
#[derive(Parse, Generate, Debug, PartialEq)]
struct Config {
  name: String,
  #[marquage(rest)]
  extra: Map,
}

#[test]
fn rest_field_collects_unknown_keys() {
  let source = r###"
name = "demo";
port = 8080;
enabled = true;
"###;
  let parsed: Config = from_str(source).unwrap();
  assert_eq!(parsed.name, "demo");
  assert_eq!(parsed.extra.len(), 2);
  assert_eq!(parsed.extra["port"], Value::UnsignedIntegerNumber(8080));
  assert_eq!(parsed.extra["enabled"], Value::Boolean(true));
}

#[test]
fn rest_field_is_empty_when_all_keys_are_known() {
  let parsed: Config = from_str(r###"name = "demo";"###).unwrap();
  assert!(parsed.extra.is_empty());
}

/// Generating puts the rest entries back, without overriding named fields.
#[test]
fn generate_restores_rest_entries() {
  let source = r###"
name = "demo";
port = 8080;
"###;
  let parsed: Config = from_str(source).unwrap();
  let generated = parsed.generate();
  let Value::Object(map) = generated else { panic!("expected object") };
  assert_eq!(map["name"], Value::QuotedString("demo".to_string()));
  assert_eq!(map["port"], Value::UnsignedIntegerNumber(8080));
}

/// Named fields win over keys with the same name inside the rest map.
#[test]
fn named_fields_take_precedence_over_rest_on_generate() {
  let config = Config {
    name: "demo".to_string(),
    extra: Map::from([("name".to_string(), Value::QuotedString("other".to_string()))]),
  };
  let Value::Object(map) = config.generate() else { panic!("expected object") };
  assert_eq!(map["name"], Value::QuotedString("demo".to_string()));
}

/// Rest fields also work on named enum variants.
#[derive(Parse, Generate, Debug, PartialEq)]
enum Message {
  Text {
    body: String,
    #[marquage(rest)]
    extra: Map,
  },
}

#[test]
fn rest_field_works_on_enum_variants() {
  let parsed: Message = from_str(r###"body = "hi"; from = "me";"###).unwrap();
  match parsed {
    Message::Text { body, extra } => {
      assert_eq!(body, "hi");
      assert_eq!(extra.len(), 1);
      assert_eq!(extra["from"], Value::QuotedString("me".to_string()));
    },
  }
}
