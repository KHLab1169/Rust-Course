# Practice: Roman numerals

Write roman_value(c) and roman_to_int(s).

Specification:
- roman_value returns the value of one Roman numeral character as Option<u32>: I 1, V 5, X 10, L 50, C 100, D 500, M 1000, None for anything else. Use match.
- roman_to_int converts a whole numeral: add each value, except subtract a value that comes before a larger one (IV is 4). Return None if any character is invalid or the string is empty.

Examples:
- roman_to_int("MCMXCIV") returns Some(1994)
- roman_to_int("XLII") returns Some(42)
- roman_to_int("ABC") returns None

Edge cases: roman_to_int("") returns None; lower case is invalid.

## Hints

- Walk the numeral from right to left with s.chars().rev(), remembering the previous value.
- A value smaller than the one to its right is subtracted (the I in IV), otherwise it is added.
- Keep a bool that turns false when roman_value(c) is None (or the string is empty), and return None at the end if it did.

## Explanation

Reading from the right makes the subtract rule a single comparison with the previous value. Remembering that a character was invalid and answering None at the end means a half-converted total never escapes.
