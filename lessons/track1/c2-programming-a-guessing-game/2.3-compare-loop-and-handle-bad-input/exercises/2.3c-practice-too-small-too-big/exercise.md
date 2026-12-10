# Practice: Too small, too big

Write feedback(secret, guess) that returns what the guessing game says about one guess.

Specification:
- Return "Too small!", "Too big!" or "You win!" as a String.
- Compare with cmp and match on std::cmp::Ordering.

Examples:
- feedback(50, 20) returns "Too small!"
- feedback(50, 80) returns "Too big!"
- feedback(50, 50) returns "You win!"

Edge cases: the numbers right next to the secret, 49 and 51, are too small and too big.

## Hints

- guess.cmp(&secret) gives Ordering::Less, Ordering::Greater or Ordering::Equal.
- match on it with one arm for each of the three.
- Each arm gives back its message: Ordering::Less => String::from("Too small!"),

## Explanation

match on Ordering makes you handle all three outcomes, so no case is forgotten. Comparing guess with secret (not the other way round) decides whether Less means too small, which is the classic swapped-message bug.
