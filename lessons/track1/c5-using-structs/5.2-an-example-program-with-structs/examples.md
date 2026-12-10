# Examples for 5.2

## Worked example: Rectangles with a struct and dbg!

dbg! prints to standard error with the file and line, returns the value, and takes ownership unless you pass a reference. It is the quickest way to peek at a value while debugging. Passing &Rectangle lets area read the struct without taking it.

## Example 1: Three versions of the same program

All three versions compute 1500, but only the struct version says what the numbers mean, and `area(&rect)` borrows rather than taking the rectangle. `{:?}` prints the debug form on one line; `{:#?}` spreads it over several lines with indentation, easier to read for nested data.

## Example 2: dbg! returns its value

`dbg!` printed the expression `30 * scale` with its value and returned 60 into the struct field, so the program's behaviour did not change. Debug output goes to standard error with the file and line number, which is why it appears with `[main.rs:...]` prefixes. Passing `&rect` kept ownership in `main`.
