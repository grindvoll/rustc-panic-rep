//se darling::{FromDeriveInput, FromMeta};
use proc_macro2::TokenStream;
use quote::quote;
use syn::{spanned::Spanned, Data, DeriveInput};

//use crate::parse::LitFloatOrIdent;

//pub mod parse;
//pub mod schema_provider;

pub enum DeriveOption {
    Mutable,
    Immutable,
}

#[derive(Debug)]
struct StringFieldOption {
    label: String,
    // small: Option<SmallStringOption>,
}

impl StringFieldOption {
    fn default() -> Result<Self, syn::Error> {
        Ok(Self {
            label: "Default Label".to_string(),
        })
    }
}

pub fn simple_derive(input: TokenStream) -> TokenStream {
    // Step 1: Parse the input as a DeriveInput; this captures the entire type that is the
    // source for the derive macro.
    let input: DeriveInput = syn::parse2(input).expect("not a valid derive source");

    match input.data {
        Data::Struct(data) => {
            println!("All fields span: {:?}", data.fields.span());
            for f in &data.fields {
                let field_option = match StringFieldOption::default() {
                    Ok(v) => v,
                    Err(e) => {
                        return quote! {};
                        //return e.write_errors();
                        /*return compile_error_stream(
                            e.span(),
                            &format!(
                                "{}. Legal fields are:\n min: Minimum value for field\n max: Maximum value for field\n label: Label for field",
                                e
                            ),
                        );*/
                    }
                };
            }
        }
        Data::Enum(_) => {
            // Handle enum case if needed
        }
        _ => (),
    }

    // Note here that the quote! macro produces a proc_macro2::TokenStream directly

    quote! {}
}
