//! Conversions between Rust types and [`Value`].

use std::path::{Path, PathBuf};

use crate::error::CastError;

use super::{Generable, Map, Parseable, Value};

macro_rules! impl_p_for_unsigned {
  ($($i: ident),*) => {
    $(
      impl Parseable for $i {
        fn parse(v: Value) -> Result<Self, CastError> {
          match v {
            Value::UnsignedIntegerNumber(n) => {
              <$i>::try_from(n).map_err(|_| CastError::IncompatibleType)
            },
            _ => Err(CastError::IncompatibleType),
          }
        }
      }
    )*
  };
}

impl_p_for_unsigned!(u8, u16, u32, u64, u128, usize);

macro_rules! impl_p_for_signed {
  ($($i: ident),*) => {
    $(
      impl Parseable for $i {
        fn parse(v: Value) -> Result<Self, CastError> {
          match v {
            Value::SignedIntegerNumber(n) => {
              <$i>::try_from(n).map_err(|_| CastError::IncompatibleType)
            },
            _ => Err(CastError::IncompatibleType),
          }
        }
      }
    )*
  };
}

impl_p_for_signed!(i8, i16, i32, i64, i128, isize);

impl Parseable for bool {
  fn parse(v: Value) -> Result<Self, CastError> {
    match v {
      Value::Boolean(b) => Ok(b),
      _ => Err(CastError::IncompatibleType),
    }
  }
}

impl Parseable for String {
  fn parse(v: Value) -> Result<Self, CastError> {
    match v {
      Value::RawString(s) | Value::QuotedString(s) => Ok(s),
      _ => Err(CastError::IncompatibleType),
    }
  }
}

impl Parseable for PathBuf {
  fn parse(v: Value) -> Result<Self, CastError> {
    match v {
      Value::RawString(s) | Value::QuotedString(s) => Ok(PathBuf::from(s)),
      _ => Err(CastError::IncompatibleType),
    }
  }
}

impl Parseable for f32 {
  fn parse(v: Value) -> Result<Self, CastError> {
    match v {
      Value::FloatNumber(f) => Ok(f),
      _ => Err(CastError::IncompatibleType),
    }
  }
}

impl Parseable for f64 {
  fn parse(v: Value) -> Result<Self, CastError> {
    match v {
      Value::FloatNumber(f) => Ok(f as f64),
      _ => Err(CastError::IncompatibleType),
    }
  }
}

impl<T: Parseable> Parseable for Box<T> {
  fn parse(v: Value) -> Result<Self, CastError> {
    Ok(Box::new(T::parse(v)?))
  }
}

impl Parseable for Box<str> {
  fn parse(v: Value) -> Result<Self, CastError> {
    match v {
      Value::RawString(s) | Value::QuotedString(s) => Ok(s.into_boxed_str()),
      _ => Err(CastError::IncompatibleType),
    }
  }
}

impl Parseable for Box<Path> {
  fn parse(v: Value) -> Result<Self, CastError> {
    match v {
      Value::RawString(s) | Value::QuotedString(s) => Ok(PathBuf::from(s).into_boxed_path()),
      _ => Err(CastError::IncompatibleType),
    }
  }
}

impl<T: Parseable> Parseable for Vec<T> {
  fn parse(v: Value) -> Result<Self, CastError> {
    match v {
      Value::Array(arr) => {
        let mut res = Vec::with_capacity(arr.len());
        for i in arr {
          res.push(T::parse(i)?);
        }
        Ok(res)
      },
      _ => Err(CastError::IncompatibleType),
    }
  }
}

impl<T: Parseable> Parseable for Option<T> {
  fn parse(v: Value) -> Result<Self, CastError> {
    match v {
      Value::Void => Ok(None),
      v => Ok(Some(T::parse(v)?)),
    }
  }
}

impl<T: Parseable> Parseable for Box<[T]> {
  fn parse(v: Value) -> Result<Self, CastError> {
    match v {
      Value::Array(arr) => {
        let res: Result<Vec<T>, _> = arr.into_iter().map(T::parse).collect();
        Ok(res?.into_boxed_slice())
      },
      _ => Err(CastError::IncompatibleType),
    }
  }
}

impl Parseable for () {
  fn parse(v: Value) -> Result<Self, CastError> {
    match v {
      Value::Void => Ok(()),
      Value::Array(arr) if arr.is_empty() => Ok(()),
      _ => Err(CastError::IncompatibleType),
    }
  }
}

macro_rules! impl_p_for_array {
  ($($n: expr),+) => {
    $(
      impl<T:Parseable> Parseable for [T; $n] {
        fn parse(v: Value) -> Result<Self, CastError> {
          match v {
            Value::Array(arr) => {
              if arr.len() != $n {
                return Err(CastError::IncompatibleType);
              }

              let res: Result<Vec<T>, _> = arr.into_iter().map(T::parse).collect();
              res?.try_into().map_err(|_| CastError::IncompatibleType)
            },
            _ => Err(CastError::IncompatibleType)
          }
        }
      }
    )*
  };
}

impl_p_for_array! {
  1, 2, 3, 4, 5, 6, 7, 8, 9,
  10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20
}

macro_rules! impl_g_for_unsigned {
  ($($i: ident),*) => {
    $(
      impl Generable for $i {
        fn generate(self) -> Value {
          Value::UnsignedIntegerNumber(
            u32::try_from(self).expect("unsigned integer does not fit into Marquage's u32"),
          )
        }

        fn generate_ref(&self) -> Value {
          Value::UnsignedIntegerNumber(
            u32::try_from(*self).expect("unsigned integer does not fit into Marquage's u32"),
          )
        }
      }
    )*
  };
}
impl_g_for_unsigned!(u8, u16, u32, u64, u128, usize);

macro_rules! impl_g_for_signed {
  ($($i: ident),*) => {
    $(
      impl Generable for $i {
        fn generate(self) -> Value {
          Value::SignedIntegerNumber(
            i32::try_from(self).expect("signed integer does not fit into Marquage's i32"),
          )
        }

        fn generate_ref(&self) -> Value {
          Value::SignedIntegerNumber(
            i32::try_from(*self).expect("signed integer does not fit into Marquage's i32"),
          )
        }
      }
    )*
  };
}

impl_g_for_signed!(i8, i16, i32, i64, i128, isize);

impl Generable for bool {
  fn generate(self) -> Value {
    Value::Boolean(self)
  }

  fn generate_ref(&self) -> Value {
    Value::Boolean(*self)
  }
}

impl Generable for String {
  fn generate(self) -> Value {
    Value::QuotedString(self)
  }

  fn generate_ref(&self) -> Value {
    Value::QuotedString(self.clone())
  }
}

impl Generable for PathBuf {
  fn generate(self) -> Value {
    Value::QuotedString(self.to_string_lossy().into_owned())
  }

  fn generate_ref(&self) -> Value {
    Value::QuotedString(self.to_string_lossy().into_owned())
  }
}

impl Generable for &str {
  fn generate(self) -> Value {
    Value::QuotedString(self.to_string())
  }

  fn generate_ref(&self) -> Value {
    Value::QuotedString(self.to_string())
  }
}

impl Generable for &Path {
  fn generate(self) -> Value {
    Value::QuotedString(self.to_string_lossy().into_owned())
  }

  fn generate_ref(&self) -> Value {
    Value::QuotedString(self.to_string_lossy().into_owned())
  }
}

impl Generable for f32 {
  fn generate(self) -> Value {
    Value::FloatNumber(self)
  }

  fn generate_ref(&self) -> Value {
    Value::FloatNumber(*self)
  }
}

impl Generable for f64 {
  fn generate(self) -> Value {
    Value::FloatNumber(self as f32)
  }

  fn generate_ref(&self) -> Value {
    Value::FloatNumber(*self as f32)
  }
}

impl<T: Generable> Generable for Box<T> {
  fn generate(self) -> Value {
    T::generate(*self)
  }

  fn generate_ref(&self) -> Value {
    T::generate_ref(self)
  }
}

impl Generable for Box<str> {
  fn generate(self) -> Value {
    Value::QuotedString(self.to_string())
  }

  fn generate_ref(&self) -> Value {
    Value::QuotedString(self.to_string())
  }
}

impl<T: Generable> Generable for Vec<T> {
  fn generate(self) -> Value {
    Value::Array(self.into_iter().map(T::generate).collect())
  }

  fn generate_ref(&self) -> Value {
    Value::Array(self.iter().map(T::generate_ref).collect())
  }
}

impl<T: Generable> Generable for Option<T> {
  fn generate(self) -> Value {
    if let Some(val) = self { T::generate(val) } else { Value::Void }
  }

  fn generate_ref(&self) -> Value {
    if let Some(val) = self { T::generate_ref(val) } else { Value::Void }
  }
}

impl<T: Generable> Generable for Box<[T]> {
  fn generate(self) -> Value {
    Value::Array(self.into_iter().map(T::generate).collect())
  }

  fn generate_ref(&self) -> Value {
    Value::Array(self.iter().map(T::generate_ref).collect())
  }
}

impl Generable for () {
  fn generate(self) -> Value {
    Value::Void
  }

  fn generate_ref(&self) -> Value {
    Value::Void
  }
}

macro_rules! impl_from_for_unsigned {
    ($($ty:ident),*) => {
      $(
        impl From<$ty> for Value {
          fn from(value: $ty) -> Self{
            Value::UnsignedIntegerNumber(
              u32::try_from(value).expect("unsigned integer does not fit into Marquage's u32"),
            )
          }
        }
      )*
    };
}

macro_rules! impl_from_for_signed {
    ($($ty:ident),*) => {
      $(
        impl From<$ty> for Value {
          fn from(value: $ty) -> Self{
            Value::SignedIntegerNumber(
              i32::try_from(value).expect("signed integer does not fit into Marquage's i32"),
            )
          }
        }
      )*
    };
}

impl_from_for_unsigned! {
  u8, u16, u32, u64
}

impl_from_for_signed! {
  i8, i16, i32, i64
}

impl From<bool> for Value {
  fn from(value: bool) -> Self {
    Value::Boolean(value)
  }
}

impl From<String> for Value {
  fn from(value: String) -> Self {
    Value::QuotedString(value)
  }
}

impl<'a> From<&'a str> for Value {
  fn from(value: &'a str) -> Self {
    Value::QuotedString(value.into())
  }
}

impl From<()> for Value {
  fn from(_value: ()) -> Self {
    Value::Void
  }
}

impl From<Map> for Value {
  fn from(value: Map) -> Self {
    Value::Object(value.into_iter().collect())
  }
}

impl<T> From<Vec<T>> for Value
where
  T: Into<Value>,
{
  fn from(value: Vec<T>) -> Self {
    Value::Array(value.into_iter().map(|val| val.into()).collect())
  }
}
