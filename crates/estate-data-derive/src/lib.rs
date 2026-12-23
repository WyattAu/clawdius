//! `#[derive(EstateData)]` — the estate data envelope as a one-line derive.
//!
//! Generates the [`EstateData`] implementation for a persisted state
//! type: the kind identifier comes from the attribute, and save/load
//! route through `clawdius_core::datafmt` so envelope rules (validation,
//! versioning, atomic writes) live in exactly one place.
//!
//! ```ignore
//! #[derive(serde::Serialize, serde::Deserialize, EstateData)]
//! #[estate_data(kind = "gateway.chat-state")]
//! struct ChatState { /* payload */ }
//! // -> ChatState::KIND, ChatState::save(&path), ChatState::load(&path)
//! ```
//!
//! The crate must depend on `clawdius-core` (the generated code calls
//! `::clawdius_core::datafmt`).

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

/// Derive `EstateData` (kind constant + envelope save/load).
#[proc_macro_derive(EstateData, attributes(estate_data))]
pub fn derive_estate_data(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand(&input) {
        Ok(ts) => ts.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

fn expand(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;
    let mut kind: Option<String> = None;
    for attr in &input.attrs {
        if !attr.path().is_ident("estate_data") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("kind") {
                let value: syn::LitStr = meta.value()?.parse()?;
                kind = Some(value.value());
                Ok(())
            } else {
                Err(meta.error("unknown estate_data option (expected `kind = \"...\"`)"))
            }
        })?;
    }
    let Some(kind) = kind else {
        return Err(syn::Error::new_spanned(
            input,
            "#[estate_data(kind = \"<crate>.<purpose>\")] is required",
        ));
    };
    Ok(quote! {
        impl ::clawdius_core::datafmt::EstateData for #name {
            const KIND: &'static str = #kind;
        }
    })
}
