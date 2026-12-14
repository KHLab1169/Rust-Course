# unwrap_or and friends

Write three_ways(s) that parses s as an i32 three ways and describes the results on one line: with unwrap_or(0), with unwrap_or_default(), and with a match that keeps the error message.

Specification:
- s is a &str; return a String.
- When s parses, return "S: A B ok N"; when it doesn't, return "S: A B error: MESSAGE", where A comes from unwrap_or(0), B from unwrap_or_default(), and MESSAGE is the parse error shown with {}.
- main is written for you: it prints the line for "42", "x" and "-7".

Examples:
- three_ways("42") returns "42: 42 42 ok 42"
- three_ways("x") returns "x: 0 0 error: invalid digit found in string"

Edge cases: three_ways("") returns ": 0 0 error: cannot parse integer from empty string".

## Hints

- s.parse::<i32>().unwrap_or(0) gives the number or 0.
- unwrap_or_default() gives the type's default, which is 0 for i32; the type comes from let b: i32 = ...
- match s.parse::<i32>() { Ok(n) => format!(...), Err(e) => format!(...) }, and format the error with {e}.

## Explanation

unwrap_or and unwrap_or_default both swallow the error: "x" and "0" give the same 0, so you can't tell a bad input from a real zero. The match keeps the error, and its Display text is written for people. {:?} would show the internal form, ParseIntError { kind: InvalidDigit }.
