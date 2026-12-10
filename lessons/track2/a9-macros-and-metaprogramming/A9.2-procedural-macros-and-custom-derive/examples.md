# Examples for A9.2

## Worked example: A Describe derive macro (two crates)

A procedural macro is a function from tokens to tokens that runs inside the compiler, so it lives in its own crate with proc-macro = true. syn parses the tokens into a syntax tree, and quote turns Rust-like templates back into tokens, with #name splicing in values. Errors created with syn::Error point at the user's code.

## Example 1: The heart of a derive macro, run as an ordinary program

This is exactly the code a `#[proc_macro_derive(Describe)]` function would call; running it as a normal program shows what it produces. `syn` parsed the struct's name and fields, and `quote!` generated an `impl` block (repeating one `push` per field) plus a helper function named with `format_ident!`. The enum produced a proper `syn::Error`, which in a real macro becomes a compiler error pointing at the enum's name.

## Example 2: The two-crate layout and how users call it

The derive function itself is tiny: parse, delegate to testable logic, and convert errors with `to_compile_error`. The trait (`Describe`) lives in a normal crate, and the macro in a `proc-macro = true` crate, which is the same split as serde and serde_derive. Run `cargo expand` in `app` to see the generated impl.
