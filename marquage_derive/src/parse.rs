use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{quote, quote_spanned};
use syn::{Data, DeriveInput, Error, Fields, parse_macro_input, parse_quote, spanned::Spanned};

use crate::{attrs, types};

/// Expand `#[derive(Parse)]`.
pub fn expand(input: TokenStream) -> TokenStream {
  let ast = parse_macro_input!(input as DeriveInput);
  let name = ast.ident.clone();
  let generics = types::add_trait_bounds(ast.generics.clone(), parse_quote!(Parseable));
  let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
  let span = name.span();

  let rename_all = match attrs::get_rename_all(&ast.attrs) {
    Ok(c) => c,
    Err(e) => return e.to_compile_error().into(),
  };

  let body = match &ast.data {
    Data::Struct(data_struct) => match expand_struct(&data_struct.fields, rename_all) {
      Ok(body) => body,
      Err(e) => return e.to_compile_error().into(),
    },
    Data::Enum(data_enum) => match expand_enum(&data_enum.variants, rename_all) {
      Ok(body) => body,
      Err(e) => return e.to_compile_error().into(),
    },
    _ => {
      return Error::new_spanned(ast, "Parseable trait is applicable only to structs or enums")
        .to_compile_error()
        .into();
    },
  };

  quote_spanned! { span =>
    impl #impl_generics ::marquage::Parseable for #name #ty_generics #where_clause {
      fn parse(v: ::marquage::data::Value) -> Result<Self, ::marquage::error::CastError> {
        #body
      }
    }
  }
  .into()
}

fn expand_struct(
  fields: &Fields, rename_all: Option<convert_case::Case<'static>>,
) -> syn::Result<TokenStream2> {
  let Fields::Named(fields) = fields else {
    return Err(Error::new_spanned(fields, "Parseable trait is applicable only to named field"));
  };

  let rest_index = attrs::rest_field_index(&fields.named)?;
  let field_inits = fields
    .named
    .iter()
    .enumerate()
    .map(|(index, field)| {
      let ident = field.ident.as_ref().expect("named field");
      let field_span = field.span();
      if rest_index == Some(index) {
        return Ok(quote_spanned! { field_span => #ident: map });
      }
      let rename = attrs::get_rename_with(&field.attrs, &ident.to_string(), rename_all)?;
      let expr = field_parse_expr(field, &rename)?;
      Ok(quote_spanned! { field_span => #ident: #expr })
    })
    .collect::<syn::Result<Vec<_>>>()?;

  if field_inits.is_empty() {
    return Ok(quote! {
      match v {
        ::marquage::data::Value::Object(_) => Ok(Self {}),
        _ => Err(::marquage::error::CastError::IncompatibleType),
      }
    });
  }

  Ok(quote! {
    match v {
      ::marquage::data::Value::Object(mut map) => Ok(Self { #(#field_inits),* }),
      _ => Err(::marquage::error::CastError::IncompatibleType),
    }
  })
}

fn expand_enum(
  variants: &syn::punctuated::Punctuated<syn::Variant, syn::Token![,]>,
  rename_all: Option<convert_case::Case<'static>>,
) -> syn::Result<TokenStream2> {
  let mut unit_arms = Vec::new();
  let mut unnamed_arms = Vec::new();
  let mut named_arms = Vec::new();

  for variant in variants {
    let variant_name = &variant.ident;
    let variant_span = variant.span();
    let rename = attrs::get_rename_with(&variant.attrs, &variant.ident.to_string(), rename_all)?;

    match &variant.fields {
      Fields::Unit => unit_arms.push(quote_spanned! { variant_span =>
        #rename => Ok(Self::#variant_name),
      }),
      Fields::Unnamed(fields) => {
        let field_count = fields.unnamed.len();
        let binds: Vec<_> = (0..field_count)
          .map(|i| syn::Ident::new(&format!("f{i}"), proc_macro2::Span::call_site()))
          .collect();
        let field_lets: Vec<_> = fields
          .unnamed
          .iter()
          .zip(&binds)
          .map(|(field, bind)| {
            let ty = &field.ty;
            quote_spanned! { field.span() =>
              let #bind = match __iter.next() {
                Some(v) => <#ty as ::marquage::Parseable>::parse(v.clone())?,
                None => return Err(::marquage::error::CastError::IncompatibleType),
              };
            }
          })
          .collect();
        unnamed_arms.push(quote_spanned! { variant_span =>
          if arr.len() == #field_count {
            let __result: Result<Self, ::marquage::error::CastError> = (|| {
              let mut __iter = arr.iter();
              #(#field_lets)*
              Ok(Self::#variant_name(#(#binds),*))
            })();
            if let Ok(__value) = __result {
              return Ok(__value);
            }
          }
        });
      },
      Fields::Named(fields) => {
        let rest_index = attrs::rest_field_index(&fields.named)?;
        let field_inits = fields
          .named
          .iter()
          .enumerate()
          .map(|(index, field)| {
            let ident = field.ident.as_ref().expect("named field");
            let field_span = field.span();
            if rest_index == Some(index) {
              return Ok(quote_spanned! { field_span => #ident: map });
            }
            let rename = attrs::get_rename_with(&field.attrs, &ident.to_string(), rename_all)?;
            let expr = field_parse_expr(field, &rename)?;
            Ok(quote_spanned! { field_span => #ident: #expr })
          })
          .collect::<syn::Result<Vec<_>>>()?;
        named_arms.push(quote_spanned! { variant_span =>
          {
            let __result: Result<Self, ::marquage::error::CastError> = (|| {
              let mut map = map.clone();
              Ok(Self::#variant_name { #(#field_inits),* })
            })();
            if let Ok(__value) = __result {
              return Ok(__value);
            }
          }
        });
      },
    }
  }

  let string_arm = (!unit_arms.is_empty()).then(|| {
    quote! {
      ::marquage::data::Value::RawString(s) | ::marquage::data::Value::QuotedString(s) => {
        match s.as_str() {
          #(#unit_arms)*
          _ => Err(::marquage::error::CastError::IncompatibleType),
        }
      },
    }
  });
  let array_arm = (!unnamed_arms.is_empty()).then(|| {
    quote! {
      ::marquage::data::Value::Array(arr) => {
        #(#unnamed_arms)*
        Err(::marquage::error::CastError::IncompatibleType)
      },
    }
  });
  let object_arm = (!named_arms.is_empty()).then(|| {
    quote! {
      ::marquage::data::Value::Object(map) => {
        #(#named_arms)*
        Err(::marquage::error::CastError::IncompatibleType)
      },
    }
  });

  Ok(quote! {
    match v {
      #string_arm
      #array_arm
      #object_arm
      _ => Err(::marquage::error::CastError::IncompatibleType),
    }
  })
}

/// Generate the expression that parses a single field out of a map.
///
/// The generated expression expects a local `map` to be in scope and evaluates
/// to the parsed field value (falling back to a default when the field is
/// absent and one is configured).
fn field_parse_expr(field: &syn::Field, rename: &str) -> syn::Result<TokenStream2> {
  let ty = &field.ty;
  let field_span = field.span();

  if attrs::is_skip(&field.attrs)? {
    return Ok(quote_spanned! { field_span =>
      <#ty as Default>::default()
    });
  }

  // A key occurring several times is collected into an array by the parser,
  // while a key occurring once stays a scalar. `Vec` fields accept both, so a
  // scalar is promoted to a one-element array here. `void` is kept as it is,
  // so that an `Option<Vec<T>>` field still reads it as `None`.
  let parse = if types::is_vec_field(ty) {
    quote_spanned! { field_span =>
      ::marquage::Parseable::parse(
        if data.is_void() { data } else { ::marquage::data::Value::into_array(data) }
      )
    }
  } else {
    quote_spanned! { field_span =>
      ::marquage::Parseable::parse(data)
    }
  };

  if let Some(expr) = attrs::get_default(&field.attrs, ty)? {
    return Ok(quote_spanned! { field_span =>
      if let Some(data) = map.swap_remove(#rename) {
        #parse?
      } else {
        #expr
      }
    });
  }

  if types::is_option(ty) {
    return Ok(quote_spanned! { field_span =>
      if let Some(data) = map.swap_remove(#rename) {
        #parse?
      } else {
        None
      }
    });
  }

  Ok(quote_spanned! { field_span =>
    if let Some(data) = map.swap_remove(#rename) {
      #parse?
    } else {
      return Err(::marquage::error::CastError::FieldNotFound(stringify!(#rename).to_string()));
    }
  })
}
