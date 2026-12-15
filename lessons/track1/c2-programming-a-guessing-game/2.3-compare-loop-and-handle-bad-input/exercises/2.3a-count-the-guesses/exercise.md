# Count the guesses

Change the game so it counts how many guesses the player needed and prints the count when they win.

## Hints

- Create let mut attempts = 0; before the loop.
- Add 1 to it each time a valid number is read.
- Print it inside the Equal branch, before break.

## Explanation

Counting after the parse means typing "abc" does not use up a guess. attempts must be mut because it changes; Rust would refuse to compile += on an immutable variable.

## Checklist

- Change the game so it counts how many guesses the player needed and prints the count when they win
- A guess that isn't a number doesn't add to the count
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
