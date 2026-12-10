# Recap: Programming a guessing game

## Summary

- use brings items such as std::io and rand::Rng into scope.
- Variables are immutable unless declared with mut; read_line needs a mutable String.
- Functions that can fail return Result; expect crashes with a message, match lets you handle each case.
- Crates are added under [dependencies] in Cargo.toml, and Cargo.lock pins the exact versions.
- loop repeats forever until break; continue jumps to the next round.
- Shadowing lets you reuse a name for a new value, often of a different type.

## Functions

| Call | What it does |
| --- | --- |
| io::stdin().read_line(&mut s) | Read a line of input and append it to s. |
| s.trim() | The string without spaces and newlines at either end. |
| s.parse::<u32>() | Turn text into a number; returns a Result. |
| rand::random_range(1..=100) | A random number from 1 to 100. |
| a.cmp(&b) | Compare two values and get Less, Greater or Equal. |
| loop / break / continue | Repeat, stop, or skip to the next round. |

## Next

Chapter 3 slows down and explains each building block you just used, starting with variables and types.

## Explore further

- Add a difficulty setting that changes the range to 1 to 10, 1 to 100 or 1 to 1000.
- Show a hint such as "very close" when the guess is within 5 of the answer.
