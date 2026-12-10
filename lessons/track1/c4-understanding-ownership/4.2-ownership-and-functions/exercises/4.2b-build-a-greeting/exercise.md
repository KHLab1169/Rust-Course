# Build a greeting

Write make_greeting(name: String) -> String that returns "Hello, NAME!". Call it twice with different names and print both results.

## Hints

- format! works like println! but returns a String.
- The parameter moves in; the new String moves out.
- Each call needs its own String argument.

## Explanation

format! builds a brand new String, so returning it hands ownership to the caller with no copying of the original. The name String is dropped at the end of make_greeting.

## Checklist

- Write make_greeting(name: String) -> String that returns "Hello, NAME!"
- Call it twice with different names and print both results
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
