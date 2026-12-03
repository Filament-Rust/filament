//! `#[derive(FilamentModel)]` generates name-based column access.
//!
//! Unofficial community port. Not affiliated with the Filament team.

use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, parse_macro_input};

#[proc_macro_derive(FilamentModel)]
pub fn derive_filament_model(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => fields.named.iter().collect::<Vec<_>>(),
            _ => {
                return syn::Error::new_spanned(&input, "FilamentModel needs named fields")
                    .to_compile_error()
                    .into();
            }
        },
        _ => {
            return syn::Error::new_spanned(&input, "FilamentModel needs a struct")
                .to_compile_error()
                .into();
        }
    };

    let names: Vec<_> = fields
        .iter()
        .map(|field| field.ident.as_ref().unwrap())
        .collect();
    let name_strs: Vec<String> = names.iter().map(|ident| ident.to_string()).collect();
    let gets = names.iter().zip(&name_strs).map(|(ident, column)| {
        quote! { #column => Some(self.#ident.to_string()), }
    });
    let sets = names
        .iter()
        .zip(fields.iter())
        .zip(&name_strs)
        .map(|((ident, field), column)| {
            let ty = &field.ty;
            quote! {
                #column => {
                    self.#ident = value.parse::<#ty>().map_err(|error| {
                        ::filament_support::ColumnError::Invalid {
                            column: #column.to_owned(),
                            message: error.to_string(),
                        }
                    })?;
                    Ok(())
                }
            }
        });

    let expanded = quote! {
        impl ::filament_support::FilamentModel for #name {
            fn columns() -> &'static [&'static str] {
                &[#(#name_strs),*]
            }

            fn get_column(&self, name: &str) -> Option<String> {
                match name {
                    #(#gets)*
                    _ => None,
                }
            }

            fn set_column(&mut self, name: &str, value: &str) -> Result<(), ::filament_support::ColumnError> {
                #[allow(unreachable_code)]
                match name {
                    #(#sets)*
                    _ => Err(::filament_support::ColumnError::Unknown(name.to_owned())),
                }
            }
        }
    };
    expanded.into()
}
