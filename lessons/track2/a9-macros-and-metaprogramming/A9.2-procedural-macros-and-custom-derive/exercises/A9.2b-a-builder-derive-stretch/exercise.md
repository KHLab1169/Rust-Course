# A builder derive (stretch)

Extend the proc-macro crate with #[derive(Builder)] that generates a FooBuilder with an Option field and a setter per field, and a build() returning Result<Foo, String> that names the first missing field.

## Hints

- Generate the builder name with quote::format_ident!("{}Builder", name).
- For each field emit #fname: Option<#fty> in the builder struct and a setter fn #fname(mut self, v: #fty) -> Self.
- In build, use ok_or(concat!("missing ", stringify!(#fname)))?

## Explanation

This is the famous exercise from David Tolnay's proc-macro workshop. #( ... )* in quote repeats once per element of the iterators used inside it, the code-generation mirror of macro_rules repetition.

## Checklist

- Extend the proc-macro crate with #[derive(Builder)] that generates a FooBuilder with an Option field and a setter per field, and a build() returning Result<Foo, String> that names the first missing field
- You could explain each point out loud to someone else
