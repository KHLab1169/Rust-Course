# Limited lives

Give the player seven guesses. If they run out, print the secret number and end the game. Reject numbers outside 1 to 100 with a message.

## Hints

- Count turns in a mut variable that starts at 0 and goes up by one at the top of the loop.
- When the count passes 7, print the secret and break out of the loop.
- Use if !(1..=100).contains(&guess) (the same test as guess < 1 || guess > 100) to reject out-of-range numbers, then continue to the next turn.

## Explanation

break leaves the loop as soon as the guess is right. Checking the range after parsing keeps the number check separate from the parse, so each problem gets its own message; continue goes straight back to asking.

## Checklist

- Give the player seven guesses
- The seventh guess still counts, and there is no eighth
- A correct guess ends the game without showing the out-of-guesses message
- If they run out, print the secret number and end the game
- Reject numbers outside 1 to 100 with a message
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
