# Assertions as guards

Write fn percentage(part: u32, whole: u32) -> f64 that panics with the message "whole must not be zero" when whole is 0. Call it once with good values and once with 0, and read the panic message and its location.

## Hints

- if whole == 0 { panic!("whole must not be zero"); } stops the program with that message.
- Convert to f64 before dividing.
- Run it: the first line prints 37.5%, then the second call panics and names the file and line.

## Explanation

Panicking is right when a caller breaking the rules is a bug in their code. If a zero could reasonably come from user input, returning a Result (next lesson) would be the better design.

## Checklist

- Write fn percentage(part: u32, whole: u32) -> f64 that panics with a clear message when whole is 0, using assert!
- Add a test with #[should_panic(expected = "whole must not be zero")]
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
