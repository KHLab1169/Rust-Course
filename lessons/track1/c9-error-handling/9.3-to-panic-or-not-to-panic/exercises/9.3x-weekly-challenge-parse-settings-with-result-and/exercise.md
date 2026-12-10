# Weekly challenge: Parse settings with Result and ?

This challenge mixes chapter 9: returning Result, custom error messages and the ? operator.

Specification:
- parse_line(line) splits key=value and returns Ok((key, number)) with key trimmed and value parsed as i32.
- Errors (as String): no = gives "missing ="; an empty key gives "empty key"; a value that isn't a number gives "bad number: VALUE" (value trimmed).
- total(lines) parses every line with ? and returns the sum of the values, or the first error.

Examples:
- parse_line(" width = 80") returns Ok(("width".to_string(), 80))
- parse_line("depth=deep") returns Err("bad number: deep".to_string())
- total(&["a=1", "b=2"]) returns Ok(3)

Edge cases: total(&[]) returns Ok(0).

## Hints

- split_once('=') returns an Option of the two halves; let ... else returns the missing = error.
- Trim both halves; check the key before parsing the value.
- value.parse::<i32>() gives a Result: match it to build your own message. In total, parse_line(line)? hands any error straight back.

## Explanation

Each failure gets its own message, so the caller can tell the user exactly what is wrong. The ? operator keeps total short: the first bad line ends the function with that line's error.
