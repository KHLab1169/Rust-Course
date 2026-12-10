# Practice: A hashmap! macro

Write a declarative macro hashmap! that builds a HashMap from key => value pairs.

Specification:
- hashmap!{ "a" => 1, "b" => 2 } creates a HashMap with those entries.
- hashmap!{} creates an empty map.
- A trailing comma is allowed.
- Each key and value expression is evaluated exactly once.

Examples:
- let m = hashmap!{ "tea" => 3, "jam" => 1 }; m["tea"] is 3

Edge cases: works with any key type that HashMap accepts, such as numbers.

## Hints

- $( ... ),* repeats a pattern separated by commas; $(,)? allows one optional trailing comma.
- The double braces {{ }} make the expansion a block expression that ends with map.
- Write ::std::collections::HashMap with a leading :: so it works wherever the macro is used.

## Explanation

macro_rules! matches tokens, not types, and expands at compile time, which is how vec! works too. The trailing comma rule and the fully qualified path are the details that make a macro pleasant for other people to use.
