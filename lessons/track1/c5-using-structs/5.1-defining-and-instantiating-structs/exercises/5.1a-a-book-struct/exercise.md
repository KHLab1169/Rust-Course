# A Book struct

Define a Book struct with title, author (both String) and pages (u32). Derive Debug, create two books, and print one with {:?} and the other with {:#?}.

## Hints

- Put #[derive(Debug)] on the line above struct Book.
- Create one with Book { title: String::from(...), author: ..., pages: 300 }.
- {:#?} prints each field on its own line.

## Explanation

Debug is a trait; derive writes the implementation for you. {:#?} is the pretty-printed form and is much easier to read for structs with several fields.

## Checklist

- Define a Book struct with title, author (both String) and pages (u32)
- Derive Debug, create two books, and print one with {:?} and the other with {:#?}
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
