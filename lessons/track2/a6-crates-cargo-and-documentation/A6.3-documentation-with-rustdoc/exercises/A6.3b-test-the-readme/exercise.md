# Test the README

Include your README.md in the crate docs with #![doc = include_str!("../README.md")] so the README's Rust code blocks run as doc tests.

## Hints

- Put the attribute at the top of lib.rs.
- Code blocks marked ```rust in the README become doc tests.
- Mark blocks that should not run with ```text or ```ignore.

## Explanation

README examples are what most people copy first. Testing them means the very first impression of your crate is code that actually compiles.

## Checklist

- Include your README.md in the crate docs with #![doc = include_str!("../README.md")] so the README's Rust code blocks run as doc tests
- You could explain each point out loud to someone else
