# FizzBuzz

Write fizzbuzz(n) that returns what FizzBuzz says for one number; main prints it for 1 to 30.

Specification:
- n is an i32; return a String.
- Return "Fizz" for multiples of 3, "Buzz" for multiples of 5, "FizzBuzz" for multiples of both, and the number itself otherwise.

Examples:
- fizzbuzz(1) returns "1"
- fizzbuzz(9) returns "Fizz"
- fizzbuzz(10) returns "Buzz"
- fizzbuzz(15) returns "FizzBuzz"

Edge cases: 30 is a multiple of both, so it's "FizzBuzz" too.

## Hints

- Check the multiple of 15 first, otherwise it never gets a chance.
- Use else if for the other two cases, and format!("{n}") to turn the number into a String.
- In main, loop with for i in 1..=30 and print fizzbuzz(i).

## Explanation

Order matters in an if-else chain because the first true condition wins: checking 3 first answers "Fizz" for 15 and never looks further. A neat alternative is match (n % 3, n % 5) { (0, 0) => ..., (0, _) => ..., (_, 0) => ..., _ => ... }, which you will meet in Chapter 6.
