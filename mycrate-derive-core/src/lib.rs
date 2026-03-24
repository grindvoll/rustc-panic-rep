//se darling::{FromDeriveInput, FromMeta};
use proc_macro2::TokenStream;
use quote::quote;

// Note: These two unused imports are needed to trigger the error. Removing either of them causes the
// error to go away.
use syn::{Data, DeriveInput};

pub fn simple_derive(_input: TokenStream) -> TokenStream {
    // This unused variable must be here to trigger the error. Removing it, or prefixing it with an
    // underscore (_) causes the error to go away.
    let name = "";
    quote! {}
}
