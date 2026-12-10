use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields};

fn describe_derive(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(name, "Describe can only be derived for structs"));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(name, "Describe needs named fields"));
    };
    let names: Vec<_> = fields.named.iter().map(|f| f.ident.clone().unwrap()).collect();
    let labels: Vec<String> = names.iter().map(|n| n.to_string()).collect();
    let helper = format_ident!("describe_{}", name.to_string().to_lowercase());
    Ok(quote! {
        impl Describe for #name {
            fn describe(&self) -> String {
                let mut parts = Vec::new();
                #( parts.push(format!("{}={:?}", #labels, self.#names)); )*
                format!("{} {{ {} }}", stringify!(#name), parts.join(", "))
            }
        }
        pub fn #helper(x: &#name) -> String { x.describe() }
    })
}

fn main() {
    let input: DeriveInput = syn::parse_str("struct Order { id: u32, customer: String, paid: bool }").unwrap();
    let generated = describe_derive(input).unwrap();
    let file: syn::File = syn::parse2(generated).unwrap();
    println!("generated {} items:", file.items.len());
    for item in &file.items {
        let text = quote!(#item).to_string();
        println!("  {}...", &text[..text.len().min(70)]);
    }

    let bad: DeriveInput = syn::parse_str("enum Color { Red, Green }").unwrap();
    println!("enum input -> error: {}", describe_derive(bad).unwrap_err());
}