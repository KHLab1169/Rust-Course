// --- describe_derive/Cargo.toml ---
// [lib]
// proc-macro = true
// [dependencies]
// syn = "2"
// quote = "1"
// proc-macro2 = "1"

// --- describe_derive/src/lib.rs ---
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields};

#[proc_macro_derive(Describe)]
pub fn derive_describe(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);
    let name = &ast.ident;
    let fields: Vec<String> = match &ast.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(named) => named.named.iter().map(|f| f.ident.as_ref().unwrap().to_string()).collect(),
            _ => vec![],
        },
        _ => {
            return syn::Error::new_spanned(name, "Describe only supports structs")
                .to_compile_error()
                .into();
        }
    };
    let list = fields.join(", ");
    quote! {
        impl #name {
            pub fn describe() -> String {
                format!("{} {{ {} }}", stringify!(#name), #list)
            }
        }
    }
    .into()
}

// --- app/src/main.rs ---  (depends on describe_derive)
// use describe_derive::Describe;
// #[derive(Describe)]
// struct User { id: u32, email: String }
// fn main() { println!("{}", User::describe()); } // User { id, email }