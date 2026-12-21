use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{quote, quote_spanned};
use syn::{Data, DeriveInput, Error, Fields, parse_macro_input, parse_quote, spanned::Spanned};

use crate::{attrs, types};

/// Expand `#[derive(Generate)]`.
pub fn expand(input: TokenStream) -> TokenStream {
  let ast = parse_macro_input!(input as DeriveInput);
  let name = ast.ident.clone();
  let generics = types::add_trait_bounds(ast.generics.clone(), parse_quote!(Generable));
  let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
  let span = name.span();

  let rename_all = match attrs::get_rename_all(&ast.attrs) {
    Ok(c) => c,
    Err(e) => return e.to_compile_error().into(),
  };

  let (generate_body, generate_ref_body) = match &ast.data {
    Data::Struct(data_struct) => match expand_struct(&data_struct.fields, rename_all) {
      Ok(bodies) => bodies,
      Err(e) => return e.to_compile_error().into(),
    },
    Data::Enum(data_enum) => match expand_enum(&data_enum.variants, rename_all) {
      Ok(bodies) => bodies,
      Err(e) => return e.to_compile_error().into(),
    },
    _ => {
      return Error::new_spanned(ast, "Generable trait is applicable only to structs or enums")
        .to_compile_error()
        .into();
    },
  };

  quote_spanned! { span =>
    impl #impl_generics ::marquage::Generable for #name #ty_generics #where_clause {
      fn generate(self) -> ::marquage::data::Value {
        #generate_body
      }

      fn generate_ref(&self) -> ::marquage::data::Value {
        #generate_ref_body
      }
    }
  }
  .into()
}

fn expand_struct(
  fields: &Fields, rename_all: Option<convert_case::Case<'static>>,
) -> syn::Result<(TokenStream2, TokenStream2)> {
  let Fields::Named(fields) = fields else {
    return Err(Error::new(fields.span(), "Only named fields are supported"));
  };

  let generate_body = struct_body(&fields.named, rename_all, false)?;
  let generate_ref_body = struct_body(&fields.named, rename_all, true)?;
  Ok((generate_body, generate_ref_body))
}

fn struct_body(
  fields: &syn::punctuated::Punctuated<syn::Field, syn::Token![,]>,
  rename_all: Option<convert_case::Case<'static>>, by_ref: bool,
) -> syn::Result<TokenStream2> {
  let rest_index = attrs::rest_field_index(fields)?;
  let mut insertions = Vec::new();
  let mut rest = None;
  for (index, field) in fields.iter().enumerate() {
    let ident = field.ident.as_ref().expect("named field");
    let field_span = field.span();
    if rest_index == Some(index) {
      let value = if by_ref {
        quote_spanned! { field_span => ::marquage::Generable::generate_ref(&self.#ident) }
      } else {
        quote_spanned! { field_span => ::marquage::Generable::generate(self.#ident) }
      };
      rest = Some(
        quote_spanned! { field_span => if let ::marquage::data::Value::Object(rest) = #value {
          for (key, value) in rest {
            if map.get(&key).is_none() {
              map.insert(key, value);
            }
          }
        }},
      );
      continue;
    }
    if attrs::is_skip(&field.attrs)? {
      continue;
    }
    let rename = attrs::get_rename_with(&field.attrs, &ident.to_string(), rename_all)?;
    insertions.push(if by_ref {
      quote_spanned! { field_span =>
        map.insert(#rename.to_string(), ::marquage::Generable::generate_ref(&self.#ident));
      }
    } else {
      quote_spanned! { field_span =>
        map.insert(#rename.to_string(), ::marquage::Generable::generate(self.#ident));
      }
    });
  }

  Ok(quote! {
    ::marquage::data::Value::Object({
      let mut map = ::marquage::Map::new();
      #(#insertions)*
      #rest
      map
    })
  })
}

fn expand_enum(
  variants: &syn::punctuated::Punctuated<syn::Variant, syn::Token![,]>,
  rename_all: Option<convert_case::Case<'static>>,
) -> syn::Result<(TokenStream2, TokenStream2)> {
  let generate_arms = enum_arms(variants, rename_all, false)?;
  let generate_ref_arms = enum_arms(variants, rename_all, true)?;
  Ok((
    quote! {
      match self {
        #(#generate_arms)*
      }
    },
    quote! {
      match self {
        #(#generate_ref_arms)*
      }
    },
  ))
}

fn enum_arms(
  variants: &syn::punctuated::Punctuated<syn::Variant, syn::Token![,]>,
  rename_all: Option<convert_case::Case<'static>>, by_ref: bool,
) -> syn::Result<Vec<TokenStream2>> {
  let method = if by_ref { quote!(generate_ref) } else { quote!(generate) };
  let mut arms = Vec::new();

  for variant in variants {
    let variant_name = &variant.ident;
    let variant_span = variant.span();
    let rename = attrs::get_rename_with(&variant.attrs, &variant.ident.to_string(), rename_all)?;

    let arm = match &variant.fields {
      Fields::Unit => quote_spanned! { variant_span =>
        Self::#variant_name => ::marquage::data::Value::RawString(#rename.to_string()),
      },
      Fields::Unnamed(fields) => {
        let binds: Vec<_> = (0..fields.unnamed.len())
          .map(|i| syn::Ident::new(&format!("f{i}"), proc_macro2::Span::call_site()))
          .collect();
        quote_spanned! { variant_span =>
          Self::#variant_name(#(#binds),*) => ::marquage::data::Value::Array(vec![
            #(::marquage::Generable::#method(#binds)),*
          ]),
        }
      },
      Fields::Named(fields) => {
        let rest_index = attrs::rest_field_index(&fields.named)?;
        let mut bound = Vec::new();
        let mut insertions = Vec::new();
        let mut rest = None;
        for (index, field) in fields.named.iter().enumerate() {
          let ident = field.ident.as_ref().expect("named field");
          bound.push(ident.clone());
          if rest_index == Some(index) {
            rest = Some(
              quote_spanned! { field.span() => if let ::marquage::data::Value::Object(rest) = ::marquage::Generable::#method(#ident) {
                for (key, value) in rest {
                  if map.get(&key).is_none() {
                    map.insert(key, value);
                  }
                }
              }},
            );
            continue;
          }
          if attrs::is_skip(&field.attrs)? {
            continue;
          }
          let rename = attrs::get_rename(&field.attrs, ident.to_string())?;
          insertions.push(quote_spanned! { field.span() =>
            map.insert(#rename.to_string(), ::marquage::Generable::#method(#ident));
          });
        }
        quote_spanned! { variant_span =>
          Self::#variant_name { #(#bound,)* .. } => ::marquage::data::Value::Object({
            let mut map = ::marquage::Map::new();
            #(#insertions)*
            #rest
            map
          }),
        }
      },
    };
    arms.push(arm);
  }

  Ok(arms)
}
