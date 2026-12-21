use std::{
  borrow::Borrow,
  fmt::Debug,
  hash::Hash,
  ops::{Index, IndexMut},
};

use crate::{Generable, Parseable, data::Value, error::CastError};

/// An insertion-ordered map from keys to [`Value`]s.
///
/// This is a thin wrapper around [`indexmap::IndexMap`] that provides the
/// operations the rest of the crate needs without exposing the dependency.
#[derive(PartialEq, Clone, Default)]
pub struct Map {
  inner: indexmap::IndexMap<String, Value>,
}

impl Map {
  /// Create an empty map.
  pub fn new() -> Self {
    Self::default()
  }

  /// Create an empty map with room for at least `n` elements.
  ///
  /// # Panics
  /// Panics if `n` is zero.
  pub fn with_capacity(n: usize) -> Self {
    assert!(n != 0, "n cannot be zero");
    Self { inner: indexmap::IndexMap::with_capacity(n) }
  }

  /// Get the capacity of the map.
  pub fn capacity(&self) -> usize {
    self.inner.capacity()
  }

  /// Get the number of entries in the map.
  pub fn len(&self) -> usize {
    self.inner.len()
  }

  /// Check if the map is empty.
  pub fn is_empty(&self) -> bool {
    self.inner.is_empty()
  }

  /// Clear the map.
  pub fn clear(&mut self) {
    self.inner.clear();
  }

  /// Shorten the map, keeping the first `len` elements.
  ///
  /// Has no effect if `len` is greater than the current length.
  pub fn truncate(&mut self, len: usize) {
    self.inner.truncate(len);
  }

  /// Split the map at `at`, returning the entries after it.
  ///
  /// # Panics
  /// Panics if `at > len()`.
  pub fn split_off(&mut self, at: usize) -> Self {
    Self { inner: self.inner.split_off(at) }
  }

  /// Insert a key-value pair, returning the old value if the key existed.
  pub fn insert(&mut self, key: String, value: Value) -> Option<Value> {
    self.inner.insert(key, value)
  }

  /// Insert a key-value pair, also returning the index of the key.
  ///
  /// Returns `(index, Some(old))` if the key existed, `(index, None)` otherwise.
  pub fn insert_index(&mut self, key: String, value: Value) -> (usize, Option<Value>) {
    self.inner.insert_full(key, value)
  }

  /// Get the value for `key`.
  pub fn get<K>(&self, key: &K) -> Option<&Value>
  where
    String: Borrow<K>,
    K: ?Sized + Hash + Ord + Eq,
  {
    self.inner.get(key)
  }

  /// Get a mutable reference to the value for `key`.
  pub fn get_mut<K>(&mut self, key: &K) -> Option<&mut Value>
  where
    String: Borrow<K>,
    K: ?Sized + Hash + Ord + Eq,
  {
    self.inner.get_mut(key)
  }

  /// Remove `key`, swapping the last entry into its slot.
  pub fn swap_remove<K>(&mut self, key: &K) -> Option<Value>
  where
    String: Borrow<K>,
    K: ?Sized + Hash + Ord + Eq,
  {
    self.inner.swap_remove(key)
  }
}

impl Parseable for Map {
  fn parse(v: Value) -> Result<Self, CastError> {
    match v {
      Value::Object(map) => Ok(map),
      _ => Err(CastError::IncompatibleType),
    }
  }
}

impl Generable for Map {
  fn generate(self) -> Value {
    Value::Object(self)
  }

  fn generate_ref(&self) -> Value {
    Value::Object(self.clone())
  }
}

impl<K> Index<&K> for Map
where
  String: Borrow<K>,
  K: ?Sized + Hash + Ord + Eq,
{
  type Output = Value;

  fn index(&self, index: &K) -> &Self::Output {
    self.get(index).unwrap()
  }
}

impl<K> IndexMut<&K> for Map
where
  String: Borrow<K>,
  K: ?Sized + Hash + Ord + Eq,
{
  fn index_mut(&mut self, index: &K) -> &mut Self::Output {
    self.get_mut(index).unwrap()
  }
}

/// Iterator over shared references to a map's entries.
pub struct Iter<'a> {
  inner: indexmap::map::Iter<'a, String, Value>,
}

impl<'a> Iterator for Iter<'a> {
  type Item = (&'a String, &'a Value);

  fn next(&mut self) -> Option<Self::Item> {
    self.inner.next()
  }
}

/// Iterator over mutable references to a map's entries.
pub struct IterMut<'a> {
  inner: indexmap::map::IterMut<'a, String, Value>,
}

impl<'a> Iterator for IterMut<'a> {
  type Item = (&'a String, &'a mut Value);

  fn next(&mut self) -> Option<Self::Item> {
    self.inner.next()
  }
}

/// Owning iterator over a map's entries.
pub struct IntoIter {
  inner: indexmap::map::IntoIter<String, Value>,
}

impl Iterator for IntoIter {
  type Item = (String, Value);

  fn next(&mut self) -> Option<Self::Item> {
    self.inner.next()
  }
}

impl FromIterator<(String, Value)> for Map {
  fn from_iter<T: IntoIterator<Item = (String, Value)>>(iter: T) -> Self {
    Self { inner: indexmap::IndexMap::from_iter(iter) }
  }
}

impl IntoIterator for Map {
  type IntoIter = IntoIter;
  type Item = (String, Value);

  fn into_iter(self) -> Self::IntoIter {
    Self::IntoIter { inner: self.inner.into_iter() }
  }
}

impl<'a> IntoIterator for &'a Map {
  type IntoIter = Iter<'a>;
  type Item = (&'a String, &'a Value);

  fn into_iter(self) -> Self::IntoIter {
    Self::IntoIter { inner: self.inner.iter() }
  }
}

impl<'a> IntoIterator for &'a mut Map {
  type IntoIter = IterMut<'a>;
  type Item = (&'a String, &'a mut Value);

  fn into_iter(self) -> Self::IntoIter {
    Self::IntoIter { inner: self.inner.iter_mut() }
  }
}

impl<const N: usize> From<[(String, Value); N]> for Map {
  fn from(value: [(String, Value); N]) -> Self {
    Self { inner: indexmap::IndexMap::from(value) }
  }
}

impl Debug for Map {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    self.inner.fmt(f)
  }
}
