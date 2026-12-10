# Describe yourself

Define trait Describe { fn describe(&self) -> String; } and implement it for a Dog struct, a Car struct and for i32. Write fn print_description(item: &impl Describe) that prints one description and call it for each, plus fn describe_twice(x: &impl Describe) -> String.

## Hints

- impl Describe for i32 is allowed because the trait is yours.
- &impl Describe accepts a reference to any type that implements the trait.
- describe_twice can call x.describe() and put the text in twice with format!("{0}; {0}", ...).

## Explanation

Each call to print_description is compiled for the concrete type it receives, so the trait costs nothing at run time. Keeping values of different types in one list needs trait objects, which chapter 18 covers.

## Checklist

- Define trait Describe { fn describe(&self) -> String; } and implement it for a Dog struct, a Car struct and for i32
- Write fn print_all(items: &[&dyn Describe]) to print them all, plus a generic fn describe_twice(x: &impl Describe)
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
