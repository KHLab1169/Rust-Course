# Practice: Errors with Result and ?

Write sum_lines(text) that adds up one integer per line, returning an error that names the bad line.

Specification:
- Blank lines (only spaces) are skipped; spaces around numbers are allowed.
- On success return Ok(total) as i64.
- On a line that isn't a number, return Err("line N: 'TEXT' is not a number") where N counts from 1 and TEXT is the trimmed line.
- Write a helper parse_line(n, line) -> Result<i64, String> that uses match on parse, and call it with ? from sum_lines.

Examples:
- sum_lines("1\n2\n\n 3 ") returns Ok(6)
- sum_lines("4\nfive") returns Err("line 2: 'five' is not a number")

Edge cases: an empty text returns Ok(0); negative numbers are fine.

## Hints

- text.lines().enumerate() gives (index, line) with the index from 0, so the line number is i + 1.
- In parse_line, match on line.parse(): Ok(value) => Ok(value), Err(_) => Err(format!(...)).
- In sum_lines, parse_line(i + 1, line)? gives the number, or returns the error from sum_lines straight away.

## Explanation

The helper turns parse's error into a message a person can act on, and ? keeps sum_lines short: each line either adds its number or ends the function with that message. Counting blank lines in N, even though they are skipped, keeps the number matching what an editor shows.
