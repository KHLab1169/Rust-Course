# Practice: Panics for bugs

Write percent(part, whole) that panics when called wrongly, because that is a bug in the caller.

Specification:
- Return part * 100 / whole as a u32 (integer division).
- If whole is 0, panic with a message containing "whole must not be zero".
- If part is greater than whole, panic with a message containing "part is larger than whole".

Examples:
- percent(1, 4) returns 25
- percent(5, 0) panics

Edge cases: percent(0, 7) returns 0; percent(7, 7) returns 100.

## Hints

- panic!("message") stops the program with that message; it takes {} placeholders like println!.
- Check the inputs first with if, then compute.
- The tests only need the expected words to appear somewhere in the panic message.

## Explanation

These conditions mean the calling code is wrong, not that the input was unlucky, so a panic with a clear message is right. #[should_panic(expected = ...)] tests that the right panic happens, not just any panic.
