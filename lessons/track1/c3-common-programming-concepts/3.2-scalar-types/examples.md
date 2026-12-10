# Examples for 3.2

## Worked example: Numbers, booleans and characters

In a debug build, overflowing an integer panics; in a release build it wraps around. When overflow is possible, say what you want with checked_, wrapping_, saturating_ or overflowing_ methods. Integer division rounds toward zero.

## Example 1: Ranges, overflow handling and conversions

The checked, saturating, wrapping and overflowing methods make overflow behaviour explicit instead of depending on the build mode. `as` silently truncated 300 to 44, while `try_from` reported the problem as an error. A char always takes 4 bytes in memory, but the crab needs 4 bytes in UTF-8 text while an ASCII letter needs 1.

## Example 2: No implicit conversions between number types

Multiplying an `i32` by an `f64` does not compile: Rust never guesses how to convert, because every implicit conversion is a chance to lose precision silently. The fix is explicit, such as `items as f64 * price` or `f64::from(items) * price`.

## Example 3: The same two questions, down a ladder: making change

Each step asks "how many full ones?" with `/` and "what is left?" with `%`, and only the leftover goes down to the next step. Shadowing `left` (lesson 3.1) keeps one name for "what is still to split". The last line does the same for seconds in one go: `total % 3600 / 60` takes what is left after the hours, then counts its full minutes.
