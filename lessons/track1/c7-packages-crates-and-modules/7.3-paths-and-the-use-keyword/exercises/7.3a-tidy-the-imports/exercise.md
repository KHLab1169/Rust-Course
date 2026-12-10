# Tidy the imports

Rewrite these four lines as one use statement with nested paths: use std::collections::HashMap; use std::collections::HashSet; use std::collections::BTreeMap; use std::io;. Use all four names in main so nothing is unused.

## Hints

- Nested paths share a common prefix: use std::{...};
- Inside the braces you can nest again, collections::{HashMap, HashSet, BTreeMap}.
- io can sit in the same braces as collections.

## Explanation

cargo fmt keeps imports like this neatly sorted. Glob imports (use std::collections::*) are shorter but make it harder to see where a name came from, so they are mostly used in tests and preludes.

## Checklist

- Rewrite these four lines as one use statement with nested paths: use std::collections::HashMap; use std::collections::HashSet; use std::collections::BTreeMap; use std::io;
- Use all four names in main so nothing is unused
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
