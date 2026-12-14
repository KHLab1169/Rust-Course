# Temperature function

Write celsius_to_fahrenheit(c) that converts degrees Celsius to Fahrenheit, then use it in main to print a small table for 0, 25, 37 and 100 degrees.

Specification:
- c is an f64; return an f64.
- Fahrenheit is Celsius times 9/5, plus 32.

Examples:
- celsius_to_fahrenheit(0.0) returns 32.0
- celsius_to_fahrenheit(100.0) returns 212.0
- celsius_to_fahrenheit(37.0) returns about 98.6

Edge cases: -40 degrees is the same on both scales: celsius_to_fahrenheit(-40.0) returns -40.0.

## Hints

- The formula is c * 9.0 / 5.0 + 32.0.
- The function body can be a single expression without a semicolon.
- In main, loop over an array of the four values and print each with {c:>5.1}.

## Explanation

Every literal has a decimal point because 9 / 5 with integers is 1: integer division throws the fraction away before you ever multiply. {c:>5.1} in main right-aligns in five characters with one decimal place, so the table lines up.
