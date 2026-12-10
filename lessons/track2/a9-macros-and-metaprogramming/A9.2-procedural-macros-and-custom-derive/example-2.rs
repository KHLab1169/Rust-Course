// describe-derive/Cargo.toml
// [lib]
// proc-macro = true
// [dependencies]
// syn = { version = "2", features = ["full"] }
// quote = "1"
// proc-macro2 = "1"

// describe-derive/src/lib.rs
use proc_macro::TokenStream;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(Describe)]
pub fn derive_describe(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match describe_derive(input) {               // the function from the previous example
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(), // a real compiler error at the right span
    }
}

// app/src/main.rs  (app depends on describe and describe-derive)
use describe::Describe;
use describe_derive::Describe;

#[derive(Describe)]
struct Order { id: u32, customer: String, paid: bool }

fn main() {
    let o = Order { id: 7, customer: "Ada".into(), paid: true };
    println!("{}", o.describe());   // Order { id=7, customer="Ada", paid=true }
}