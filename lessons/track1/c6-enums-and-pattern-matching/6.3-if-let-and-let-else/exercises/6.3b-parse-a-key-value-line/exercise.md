# Parse a key=value line

Write parse_line(line) that reads lines like "timeout=30", using let...else for each step that could fail.

Specification:
- line is a &str; return an Option<(String, i32)>: the key and the number.
- Split at the first =; spaces around the key and around the number are ignored.
- Return None if there's no =, or if the value isn't a whole number.

Examples:
- parse_line("timeout=30") returns Some((String::from("timeout"), 30))
- parse_line("timeout = 30") returns the same
- parse_line("no equals sign") returns None

Edge cases: parse_line("retries=many") is None; parse_line("level=-2") is Some((String::from("level"), -2)).

## Hints

- let Some((key, value)) = line.split_once('=') else { return None; };
- let Ok(n) = value.trim().parse::<i32>() else { return None; };
- Return Some((key.trim().to_string(), n)) at the end.

## Explanation

let...else keeps the happy path flat: each step either gives you its value or leaves the function. Without trim, " 30" doesn't parse as a number and "timeout " keeps its space, two bugs that only show up when someone writes the line with spaces.
