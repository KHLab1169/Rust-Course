# unwrap_or and friends

Given let inputs = ["42", "x", "-7"];, print each parsed as i32 three ways: with unwrap_or(0), with unwrap_or_default(), and with a match that prints the error message.

## Hints

- "x".parse::<i32>() returns Err(ParseIntError).
- unwrap_or(0) and unwrap_or_default() both give 0 for the bad input.
- In the match, Err(e) => println!("error: {e}") prints a readable message.

## Explanation

unwrap and expect panic on Err, so keep them for tests, examples and cases you have proven cannot fail. unwrap_or and its relatives give you a sensible fallback without a panic.

## Checklist

- Given let inputs = ["42", "x", "-7"];, print each parsed as i32 three ways: with unwrap_or(0), with unwrap_or_default(), and with a match that prints the error message
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
