# Examples for A10.2

## Worked example: Properties of a run-length encoder

Instead of picking examples, you state a rule ("decoding an encoding gives back the input") and proptest tries hundreds of random inputs, including strange Unicode. When a test fails it shrinks the input to the smallest failing case and saves it in proptest-regressions/ so it is retried every run.

## Example 1: Properties of a run-length encoder

Each property ran against 256 generated strings by default, including empty strings, repeated characters and arbitrary Unicode for the round trip. One example test pins a readable case, and three properties cover far more ground than hand-picked examples: decoding inverts encoding, runs are maximal, and no characters are lost.

## Example 2: Watching proptest shrink a failure to its minimal case

Random vectors of large numbers quickly overflowed the sum, which wrapped around and produced an "average" smaller than every value. Proptest then shrank the failing input down to just two values whose sum exceeds `u32::MAX`, the smallest case that shows the bug. In a normal `proptest!` test the same minimal case appears in the failure message and is saved to `proptest-regressions/`. The fix is to sum as `u64`.
