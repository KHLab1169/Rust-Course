# Walk the error chain

Write report(e), which prints an error and every source below it, one per line with "caused by", and use it on the Outer error from the example.

Specification:
- struct Outer(ParseIntError), with a Display of "invalid configuration" and a source that returns the ParseIntError, is written for you.
- fn report(e: &dyn std::error::Error) -> String returns e's message, then one line "  caused by: <message>" (two spaces first) for each source in turn, joined with newlines.

Examples:
- For Outer("x1".parse::<u16>().unwrap_err()), report gives "invalid configuration\n  caused by: invalid digit found in string".

Edge cases: an error with no source gives just its own message, with no newline. Every level of a longer chain gets its own line.

## Hints

- Start with e.to_string(), then loop with let mut cur = e.source();
- while let Some(s) = cur { ...; cur = s.source(); }
- Join the lines with newlines.

## Explanation

Printing the whole chain gives users and logs both the high-level story and the root cause. anyhow does exactly this with {:#} or {:?}, which the next lessons use.
