# Recap: Macros and metaprogramming

## Summary

- macro_rules! macros match token patterns with fragment specifiers and repetitions, and expand to ordinary code.
- Internal @rules, recursion and tt munching handle complex inputs; $crate keeps exported macros robust.
- Procedural macros live in proc-macro crates, parse input with syn and generate code with quote.
- Good macros report errors with precise spans; cargo expand shows what they generate.
- Use macros to generate items or define DSLs, and prefer functions and builders otherwise.

## Functions

| Call | What it does |
| --- | --- |
| $x:expr / $i:ident / $t:ty / $t:tt | Common fragment specifiers. |
| $( ... ),* / $( ... )+ | Zero-or-more and one-or-more repetitions. |
| #[macro_export] / $crate::path | Export a macro and refer to your own crate. |
| #[proc_macro_derive(Name)] | Define a derive macro. |
| parse_macro_input!(input as DeriveInput) | Parse tokens with syn. |
| quote! { ... #var ... } | Generate tokens. |
| cargo expand | Show macro-expanded code. |

## Next

A10 covers testing strategy, debugging and performance work.
