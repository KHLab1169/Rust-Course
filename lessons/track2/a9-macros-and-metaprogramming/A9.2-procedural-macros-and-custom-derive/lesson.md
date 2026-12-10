# Procedural macros and custom derive

How a proc-macro crate works, parsing input with syn, generating code with quote, writing a derive macro, and reporting good compile errors with syn::Error.

## Idea

**Procedural macros** are Rust functions that run at compile time, receive the code they're applied to as a stream of tokens, and return new tokens. There are three kinds: **derive macros** (`#[derive(Describe)]`, which add code next to a type), **attribute macros** (`#[route(GET, "/")]`, which transform the item they're attached to) and **function-like macros** (`sql!(...)`). They must live in their own crate with `[lib] proc-macro = true`, which is why crates like serde ship a separate `serde_derive`.

Three crates do the heavy lifting. **`proc-macro2`** provides token types usable outside the compiler (so the logic can be unit-tested). **`syn`** parses tokens into a syntax tree: `syn::parse_macro_input!(input as DeriveInput)` gives the type's name, generics, attributes and fields. **`quote`** turns Rust-like templates back into tokens: `quote! { impl #name { ... } }` interpolates variables with `#var` and repetitions with `#(...)*`.

Good macros produce **good errors**: instead of panicking, build a `syn::Error::new_spanned(node, "message")` and return `err.to_compile_error()`, so the compiler underlines the user's offending code. Use `cargo expand` (a cargo plugin) to see what any macro generates, which is the best debugging tool for both writing and using macros.

## How

- A separate crate: `[lib] proc-macro = true`; deps `syn`, `quote`, `proc-macro2`.
- `#[proc_macro_derive(Describe)] pub fn derive(input: TokenStream) -> TokenStream`.
- Parse with `syn::parse_macro_input!(input as DeriveInput)`; inspect `data`, `fields`, `attrs`.
- Generate with `quote! { ... #name ... #(#items)* }`.
- Errors: `syn::Error::new_spanned(node, msg).to_compile_error()`; inspect output with `cargo expand`.

## Common mistakes

**Panicking in a macro.** Users get an unhelpful "proc macro panicked". Return `syn::Error`.

**All logic inside the `#[proc_macro_derive]` function.** Put it in a `proc_macro2` function you can unit-test.

**Hard-coding paths like `Describe` in output.** Prefer full paths (`::describe::Describe`) so user imports don't matter.

## Key points

- Proc macros transform token streams at compile time, in a dedicated crate.
- syn parses, quote generates, proc-macro2 makes it testable.
- Report errors with `syn::Error` spans, never panics.
- `cargo expand` reveals generated code.
