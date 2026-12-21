//! Derive macros for the `marquage` facade crate.
mod attrs;
mod generate;
mod parse;
mod types;

use proc_macro::TokenStream;

/// Derive `Parseable` for a struct or enum.
///
/// Structs are parsed from an object; fields can be customised with
/// `#[marquage(rename = "...", rename_all = "...", default, default_with = ..., skip)]`.
#[proc_macro_derive(Parse, attributes(marquage))]
pub fn parseable_derive(input: TokenStream) -> TokenStream {
  parse::expand(input)
}

/// Derive `Generable` for a struct or enum.
#[proc_macro_derive(Generate, attributes(marquage))]
pub fn generable_derive(input: TokenStream) -> TokenStream {
  generate::expand(input)
}
