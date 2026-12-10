# Weekly challenge: FizzBuzz, counted

This challenge mixes chapter 3: a function, a for loop over a range, if/else and a tuple.

Write fizz_counts(n) that looks at every number from 1 to n and returns a tuple (fizz, buzz, fizzbuzz):
- fizz counts numbers divisible by 3 but not 5
- buzz counts numbers divisible by 5 but not 3
- fizzbuzz counts numbers divisible by both.

Examples:
- fizz_counts(15) returns (4, 2, 1)
- fizz_counts(5) returns (1, 1, 0)

Edge cases: fizz_counts(0) returns (0, 0, 0).

## Hints

- Keep three mut counters and loop with for i in 1..=n (the = includes n).
- Test the both-case first: i % 15 == 0. Otherwise a multiple of 15 is caught by the % 3 test.
- The last line is the tuple (fizz, buzz, both), with no semicolon.

## Explanation

The order of the tests is the whole puzzle: the most specific case has to come first. 1..n would stop before n, so fizz_counts(15) would miss the 15.
