# Tidy the imports

Rewrite the four use lines at the top of the starter as one use statement with nested paths. main uses all four names, so nothing is unused.

Specification:
- The starter imports HashMap, HashSet and BTreeMap from std::collections, and io from std, on four lines.
- Replace them with a single use std::{...}; statement that nests collections::{...} inside it.
- Don't change main.

Examples:
- use std::{fmt, io::{self, Write}}; imports fmt, io and io::Write in one statement: the same idea with other names.

Edge cases: a glob such as use std::collections::*; also compiles, but it imports everything and hides where each name comes from: list the names.

## Hints

- Shared beginnings go outside the braces: std:: is shared by all four.
- Inside, collections::{BTreeMap, HashMap, HashSet} groups the three collections.
- cargo fmt sorts the names inside the braces for you.

## Explanation

Nested paths say the same thing in less space, and keep related imports together, so a reader sees at a glance that everything comes from std. rustfmt spreads a long one over several lines, which is fine: it's still one statement.
