extern crate proc_macro; use proc_macro::TokenStream;
#[proc_macro_attribute] pub fn hook(_a:TokenStream,i:TokenStream)->TokenStream{i}
