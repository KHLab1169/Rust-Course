# Library and binary

Create a package with cargo new tally, add src/lib.rs with a pub fn add(a: i32, b: i32) -> i32, and call it from main.rs through the package name.

## Hints

- cargo new tally creates main.rs; create lib.rs yourself next to it.
- Functions are private unless marked pub.
- In main.rs call tally::add(2, 3).

## Explanation

Cargo sees both files and builds two crates with the same name. The binary depends on the library automatically, so no Cargo.toml change is needed. If you forget pub, the error says the function is private.

## Checklist

- Create a package with cargo new tally, add src/lib.rs with a pub fn add(a: i32, b: i32) -> i32, and call it from main.rs through the package name
- You could explain each point out loud to someone else
