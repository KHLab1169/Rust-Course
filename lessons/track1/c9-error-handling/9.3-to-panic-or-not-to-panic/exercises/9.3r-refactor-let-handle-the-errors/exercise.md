# Refactor: Let ? handle the errors

This code works and its tests pass, but every error goes through a hand-written match.

Clean up:
- Replace each match that returns Err(e) unchanged with the ? operator.

The tests check the behaviour stays the same, and a last check reads your code for the pattern.

## Hints

- The ? operator after a Result gives the Ok value, or returns the Err from the function straight away.
- parse::<i32>() returns Result<i32, ParseIntError>, the same error type the functions return, so ? fits as is.
- let (a, b) = parse_pair(line)?; unpacks the pair and passes any error on.

## Explanation

Each match was four lines of ceremony around one idea: give me the value or pass the error up. ? says exactly that, so the functions shrink to what they actually do.
