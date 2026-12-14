# Build a greeting

Write make_greeting(name) that takes ownership of a name and returns a new greeting String.

Specification:
- name is a String; return a String in the form "Hello, NAME!".
- main is written for you: it calls make_greeting twice and prints both results.

Examples:
- make_greeting(String::from("Ada")) returns "Hello, Ada!"
- make_greeting(String::from("Linus")) returns "Hello, Linus!"

Edge cases: an empty name gives "Hello, !".

## Hints

- format! works like println! but returns a String.
- The parameter moves in; the new String moves out.
- Each call needs its own String argument.

## Explanation

format! builds a brand new String, so returning it hands ownership to the caller with no copying of the original. The name String is dropped at the end of make_greeting.
