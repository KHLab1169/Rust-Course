# Examples for 2.1

## Worked example: Reading one line of input

Variables are immutable by default, so guess needs mut. read_line returns a Result, which expect turns into a crash with your message if reading failed. trim removes the newline that pressing Enter adds.

## Example 1: Reading a line and seeing what you got

The input was "  42" plus a newline, and `read_line` kept all of it: the debug form shows the spaces and the `\n`, which is why the first `println!` printed an extra blank line. `trim()` gives the clean text. The byte count includes the newline.

## Example 2: Forgetting mut

Without `mut`, the compiler refuses to hand out a mutable reference to `guess`, and its help line suggests exactly the fix: make the binding mutable. Immutability by default means every variable that changes is clearly marked.
