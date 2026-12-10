# Examples for 11.1

## Worked example: A tested module

assert_eq! and assert_ne! print both values when they fail, which is why the values must implement PartialEq and Debug. A custom message after the condition makes failures far easier to understand when you come back to them later.

## Example 1: A tested module with every kind of check

Four tests passed, including the `should_panic` test, whose expected text matched the panic message, and the test returning `Result`, which used `?`. The last test is wrong on purpose: its failure report shows the left and right values and the custom message, which is exactly what you need to find the bug (here, a bug in the test's expectation).

## Example 2: assert_eq! needs Debug to print the values

`assert_eq!` prints both values when they differ, so it needs them to implement `Debug`, and the compiler says so (it checks even though this test would pass). Adding `#[derive(Debug, PartialEq)]` to the struct fixes it. Deriving `Debug` on your types is almost always worth it for this reason.
