use syn::{GenericParam, Generics, Type, TypeParamBound};

pub fn add_trait_bounds(mut generics: Generics, bound: TypeParamBound) -> Generics {
  for param in &mut generics.params {
    if let GenericParam::Type(type_param) = param {
      type_param.bounds.push(bound.clone());
    }
  }
  generics
}

/// Check if a type is `Option<T>`.
///
/// Only the last path segment is matched, so fully-qualified paths like
/// `std::option::Option<T>` are recognized as well.
pub fn is_option(ty: &Type) -> bool {
  match ty {
    Type::Path(path) if path.qself.is_none() => {
      path.path.segments.last().is_some_and(|seg| seg.ident == "Option")
    },
    _ => false,
  }
}

/// Check if a type is `Vec<T>`.
///
/// Only the last path segment is matched, so fully-qualified paths like
/// `std::vec::Vec<T>` are recognized as well.
pub fn is_vec(ty: &Type) -> bool {
  match ty {
    Type::Path(path) if path.qself.is_none() => {
      path.path.segments.last().is_some_and(|seg| seg.ident == "Vec")
    },
    _ => false,
  }
}

/// The payload of `Option<T>`, or `ty` itself if it is not an `Option`.
fn option_payload(ty: &Type) -> &Type {
  let Type::Path(path) = ty else { return ty };
  if path.qself.is_some() {
    return ty;
  }
  let Some(segment) = path.path.segments.last() else {
    return ty;
  };
  if segment.ident != "Option" {
    return ty;
  }
  let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments else {
    return ty;
  };
  match arguments.args.first() {
    Some(syn::GenericArgument::Type(payload)) => payload,
    _ => ty,
  }
}

/// Check if a field of type `ty` accepts a scalar as a one-element array,
/// i.e. `ty` is a `Vec<T>` or an `Option<Vec<T>>`.
///
/// Such a field is filled either by a key occurring several times, which the
/// parser collects into an array, or by a key occurring once, which stays a
/// scalar and is promoted to an array while parsing.
pub fn is_vec_field(ty: &Type) -> bool {
  is_vec(option_payload(ty))
}

/// Check if a type is `Map`.
///
/// Only the last path segment is matched, so `marquage::Map` is recognized.
pub fn is_map(ty: &Type) -> bool {
  match ty {
    Type::Path(path) if path.qself.is_none() => {
      path.path.segments.last().is_some_and(|seg| seg.ident == "Map")
    },
    _ => false,
  }
}
