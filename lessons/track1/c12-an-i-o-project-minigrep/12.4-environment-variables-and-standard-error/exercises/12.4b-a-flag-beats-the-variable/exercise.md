# A flag beats the variable

Let a --ignore-case (or -i) argument anywhere on the command line turn on case-insensitive search too, and add tests for build that check both the flag and its absence.

## Hints

- Walk the arguments after the program name (&args[1..]): a -i or --ignore-case turns the flag on, anything else not starting with - is positional.
- The two positional arguments are the query and the path; fewer than two is an error.
- Pass the environment value in as a parameter so tests do not depend on the real environment: build(args, env_ignore: bool).

## Explanation

Passing the environment in as a parameter (dependency injection) is what makes build testable. Real tools use the clap crate for argument parsing, covered in Track 2.

## Checklist

- Let a --ignore-case (or -i) argument anywhere on the command line turn on case-insensitive search too, and add tests for build that check both the flag and its absence
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
