use std::fmt::Display;

use paste::paste;

use crate::error::CastError;

use super::{Generable, Index, Map, Parseable};

/// Values that represent data structure in `Marquage`.
///
/// |[`Value`]|Data Structure|
/// |:-:|:-:|
/// |Void|void|
/// |RawString|string|
/// |QuotedString|"string"|
/// |Boolean|true<br>false|
/// |FloatNumber|0.1<br>-0.1|
/// |UnsignedIntegerNumber|1|
/// |SignedIntegerNumber|-1|
/// |Object|{}|
/// |Array|[]|
#[derive(Debug, PartialEq, Clone)]
pub enum Value {
  /// Representing literal `void`.
  Void,

  /// Representing a quoted string.
  QuotedString(String),
  /// Representing an unquoted string.
  RawString(String),

  /// Representing boolean.
  Boolean(bool),

  /// Representing float number.
  FloatNumber(f32),
  /// Representing unsigned integer number.
  UnsignedIntegerNumber(u32),
  /// Representing signed integer number.
  SignedIntegerNumber(i32),

  /// Representing an object.
  Object(Map),
  /// Representing an array.
  Array(Vec<Value>),
}

impl Parseable for Value {
  fn parse(v: Value) -> Result<Self, CastError> {
    Ok(v)
  }
}

impl Generable for Value {
  fn generate(self) -> Value {
    self
  }

  fn generate_ref(&self) -> Value {
    self.clone()
  }
}

impl<T> std::ops::Index<T> for Value
where
  T: Index,
{
  type Output = Value;

  fn index(&self, index: T) -> &Self::Output {
    static VOID: Value = Value::Void;
    index.index_into(self).unwrap_or(&VOID)
  }
}

impl<T> std::ops::IndexMut<T> for Value
where
  T: Index + Display,
{
  fn index_mut(&mut self, index: T) -> &mut Value {
    let data = index.index_into_mut(self);
    match data {
      Some(c) => c,
      None => panic!("No such element indexed by {}", index),
    }
  }
}

macro_rules! impl_enum_methods {
  ($name:ident, $variant:ident, $ret:ty) => {
    paste! {
      #[doc = "check if value is " $name "."]
      pub fn [<is_ $name>](&self) -> bool {
          matches!(self, Self::$variant(_))
      }

      #[doc = "get content ref of " $name "."]
      pub fn [<as_ $name _ref>](&self) -> Option<&$ret> {
        match self {
          Self::$variant(obj) => Some(obj),
          _ => None,
        }
      }

      #[doc = "get mutable content ref of " $name "."]
      pub fn [<as_ $name _mut>](&mut self) -> Option<&mut $ret> {
        match self {
          Self::$variant(obj) => Some(obj),
          _ => None,
        }
      }

      #[doc = "get content of " $name "."]
      pub fn [<as_ $name>](self) -> Option<$ret> {
        match self {
          Self::$variant(obj) => Some(obj),
          _ => None,
        }
      }
    }
  };
}

impl Value {
  impl_enum_methods!(object, Object, Map);
  impl_enum_methods!(array, Array, Vec<Value>);
  impl_enum_methods!(boolean, Boolean, bool);
  impl_enum_methods!(unsigned_number, UnsignedIntegerNumber, u32);
  impl_enum_methods!(signed_number, SignedIntegerNumber, i32);
  impl_enum_methods!(float_number, FloatNumber, f32);

  #[doc = "check if value is void."]
  pub fn is_void(&self) -> bool {
    matches!(self, Self::Void)
  }

  #[doc = "check if value is quoted string."]
  pub fn is_quoted_string(&self) -> bool {
    matches!(self, Self::QuotedString(..))
  }

  #[doc = "check if value is raw string."]
  pub fn is_raw_string(&self) -> bool {
    matches!(self, Self::RawString(..))
  }

  #[doc = "get content ref of string."]
  pub fn as_string_ref(&self) -> Option<&String> {
    match self {
      Self::QuotedString(s) | Self::RawString(s) => Some(s),
      _ => None,
    }
  }

  #[doc = "get mutable content ref of string."]
  pub fn as_string_mut(&mut self) -> Option<&mut String> {
    match self {
      Self::QuotedString(s) | Self::RawString(s) => Some(s),
      _ => None,
    }
  }

  #[doc = "get content of string."]
  pub fn as_string(self) -> Option<String> {
    match self {
      Self::QuotedString(s) | Self::RawString(s) => Some(s),
      _ => None,
    }
  }

  /// Turn the value into an [array](Value::Array).
  ///
  /// An array is returned unchanged, while any other value is wrapped into a
  /// single-element array. It bridges a key occurring once (a scalar) and a key
  /// occurring several times (an array built by the parser), so that both of
  /// them can be parsed into a `Vec<T>`.
  pub fn into_array(self) -> Value {
    match self {
      Self::Array(arr) => Self::Array(arr),
      other => Self::Array(vec![other]),
    }
  }
}
