# Practice: Keep main thin

Write the library half of a small command-line tool: parse_args(args) turns the arguments into a Config, so main only has to print.

Specification:
- Config has public fields name: String and times: u32 and derives Debug and PartialEq.
- args are the arguments after the program name, as &[&str].
- The first argument is the name (required); the optional second is how many times to greet (default 1).
- Return Err("usage: greet NAME [TIMES]") with no name, and Err("TIMES must be a positive number") if TIMES isn't a number above 0.

Examples:
- parse_args(&["Ada"]) returns Ok(Config { name: "Ada", times: 1 })
- parse_args(&["Ada", "3"]) returns times 3

Edge cases: "0" and "-2" are rejected; extra arguments are ignored.

## Hints

- args.first() is an Option: let Some(name) = args.first() else { return Err(...); }; handles a missing name (let...else, lesson 6.3).
- args.get(1) is None when TIMES was left out.
- A match guard (Ok(n) if n > 0) rejects zero.

## Explanation

Putting the parsing in the library means it can be tested without running the program: these tests pass a slice instead of reading std::env::args. That is the book's "keep main thin" advice, and Chapter 12 builds minigrep the same way.
