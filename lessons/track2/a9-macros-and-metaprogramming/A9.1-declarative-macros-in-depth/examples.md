# Examples for A9.1

## Worked example: Generating enums with string conversion

$vis captures pub or nothing, $(#[$meta])* forwards attributes such as derive, and one repetition drives three different expansions. Macro hygiene means variables a macro creates cannot clash with the caller's. In a library, add #[macro_export] and refer to your own items as $crate::path.

## Example 1: Generating an enum with string conversions

One declaration produced the enum, a list of all variants, `as_str` and a `FromStr` implementation, keeping the names and strings in a single place. `max_of!` handled any number of arguments by recursing on the tail. Hygiene kept the macro's internal `first` separate from the caller's `first`.

## Example 2: When no rule matches

The only rule expects exactly two expressions, so the third argument produces "no rules expected the token" with an arrow at the extra comma. Clear macro errors come from writing rules for the intended forms and, for common mistakes, adding a final rule that calls `compile_error!("...")` with a helpful message.
