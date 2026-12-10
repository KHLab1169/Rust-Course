# Examples for 9.3

## Worked example: A type that validates itself

The book's version panics in new; returning Result instead lets the caller decide. Either way, any function that receives a Guess no longer needs to check the range. Use panic for broken assumptions and programmer mistakes, and Result for failures you expect to happen, like bad input or a missing file.

## Example 1: A type that can only hold valid values

Validation happens once, in `new`; because the field is private, every `Percent` in the program is guaranteed to be between 0 and 100, so `of` needs no checks. Invalid input becomes a descriptive error instead of a panic. The `expect` on a hard-coded address documents why it cannot fail.

## Example 2: The private field cannot be bypassed

Outside its module, the tuple struct's private field means `Percent(250)` cannot be written at all; the compiler reports the private field. The only way in is `Percent::new`, which validates. That is how a type makes invalid states unrepresentable.
