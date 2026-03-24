//! A simple derive macro. This is not needed to show the error, but it is included anyway.
use proc_macro::TokenStream;

#[proc_macro_derive(SimpleDerive)]
pub fn schema_provider_derive(input: TokenStream) -> TokenStream {
    mycrate_derive_core::simple_derive(input.into()).into()
}
