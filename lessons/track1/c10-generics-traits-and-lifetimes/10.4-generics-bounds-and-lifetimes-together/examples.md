# Examples for 10.4

## Worked example: All three in one signature

Lifetimes go first in the angle brackets, then type parameters. The where clause keeps long bounds out of the way so the signature stays readable.

## Example 1: All three in one signature

`longest_with_note` combines a lifetime with a bounded type. `largest` borrows from a slice of any type that can be compared and returns a reference into it; words compare alphabetically, so "tea" is the largest. `Labelled` is generic over its value while borrowing its label, and its methods exist only for values that can be displayed and compared.

## Example 2: A missing bound in a combined signature

The lifetime part is fine, but `{}` needs `T: Display` and the impl block does not promise it, so the compiler rejects the method even though this particular call uses an integer. It suggests restricting `T` with `std::fmt::Display`. Each part of a signature is checked on its own.
