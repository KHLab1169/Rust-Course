# FizzBuzz

Print the numbers 1 to 30, but print Fizz for multiples of 3, Buzz for multiples of 5 and FizzBuzz for multiples of both.

## Hints

- Loop with for i in 1..=30.
- Check the multiple of 15 first, otherwise it never gets a chance.
- Use else if for the other two cases and else to print the number.

## Explanation

Order matters in an if-else chain because the first true condition wins. A neat alternative is match (i % 3, i % 5) { (0, 0) => ..., (0, _) => ..., (_, 0) => ..., _ => ... }, which you will meet in Chapter 6.

## Checklist

- Print the numbers 1 to 30, but print Fizz for multiples of 3, Buzz for multiples of 5 and FizzBuzz for multiples of both
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
