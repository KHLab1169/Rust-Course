# Warm-up: Add up simple numerals

A warm-up for the next problem: match each character to a value and add them up.

Write simple_roman(s) that adds up the values of the Roman numerals in s, ignoring the subtraction rule for now: I = 1, V = 5, X = 10, L = 50, C = 100, D = 500, M = 1000. Any other character counts as 0.

Examples:
- simple_roman("XVI") returns 16
- simple_roman("MDCLXVI") returns 1666

Edge cases: simple_roman("") is 0; simple_roman("IIII") is 4; simple_roman("IV") is 6 here (the next problem makes it 4).

## Hints

- Loop over the characters with for c in s.chars(), keeping a running total that starts at 0.
- A match on c gives each numeral's value: 'I' => 1, 'V' => 5, and so on, with _ => 0 for anything else.
- match is an expression, so you can add its result straight away: total += match c { ... };. End the function with total.

## Explanation

match turns each character into a number, and _ catches everything else so the match covers every possible char. The next problem keeps this table and adds one rule: a smaller numeral before a bigger one is subtracted.
