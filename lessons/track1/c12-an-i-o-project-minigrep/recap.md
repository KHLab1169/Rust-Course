# Recap: An I/O project: minigrep

## Summary

- env::args().collect() reads arguments; args[0] is the program path; cargo run -- passes the rest.
- fs::read_to_string reads a whole file and returns a Result.
- Keep main thin; put parsing in Config::build returning Result and logic in run returning Result<(), Box<dyn Error>>.
- Logic in lib.rs can be tested; write the test first, then the code.
- Functions returning slices of an input need a lifetime tying the output to that input.
- env::var reads environment variables; eprintln! writes to standard error so errors are not mixed with output.

## Functions

| Call | What it does |
| --- | --- |
| env::args().collect::<Vec<String>>() | Read command-line arguments. |
| fs::read_to_string(path) | Read a file into a String. |
| process::exit(1) | Stop with a failure exit status. |
| r.unwrap_or_else(\|e\| ...) | Handle an error with a closure. |
| env::var("NAME").is_ok() | Check whether an environment variable is set. |
| eprintln!("...") | Print to standard error. |
| s.to_lowercase() | Lowercase copy for case-insensitive comparisons. |

## Next

Chapter 13 introduces closures and iterators, and uses them to make minigrep shorter and faster.

## Explore further

- Add a -c flag that prints only the number of matching lines, like grep -c.
- Search every file in a folder with std::fs::read_dir.

## Repository

minigrep

## For your CV

- Built a grep-style command-line search tool in Rust with test-driven development, case-insensitive mode and proper stderr error reporting.
