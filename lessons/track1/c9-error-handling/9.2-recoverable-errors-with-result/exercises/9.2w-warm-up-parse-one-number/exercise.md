# Warm-up: Parse one number

A warm-up for the next problem: turn text into a number, or into a clear error message.

Write parse_line(line) that returns Ok(the number) when line, with spaces around it removed, is a whole number, and otherwise Err("'TEXT' is not a number"), where TEXT is the trimmed line.

Examples:
- parse_line("12") returns Ok(12)
- parse_line(" -3 ") returns Ok(-3)
- parse_line("five") returns Err("'five' is not a number")

Edge cases: parse_line("") returns Err("'' is not a number").

## Hints

- Trim first, shadowing the name: let line = line.trim();
- line.parse::<i64>() already returns a Result: Ok(number) or Err(a parse error).
- match it: keep Ok(n) as Ok(n), and turn Err(_) into Err(format!("'{line}' is not a number")).

## Explanation

Returning Result puts the failure in the type, so the caller has to deal with it. The next problem does this for every line and uses map_err(...) with ?, which is a shorter way to write exactly this match and stop at the first bad line.
