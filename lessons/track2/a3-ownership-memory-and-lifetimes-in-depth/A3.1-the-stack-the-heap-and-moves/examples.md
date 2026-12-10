# Examples for A3.1

## Worked example: Measuring types

A String is three words on the stack (pointer, length, capacity) pointing to heap bytes, so moving it copies 24 bytes, never the text. Option<Box<T>> is the same size as Box<T> because a box is never null, so None can use the null value (the niche optimisation). Sizes here are for 64-bit targets.

## Example 1: Measuring types and watching a move

Owned buffers like String and Vec are three words; slices are two (pointer and length); Box and references are one. `Option<Box<u64>>` is still 8 bytes because a null pointer represents None, while `Option<u64>` needs extra space for its tag. Moving a million-element vector copied only its 24-byte header: the heap buffer did not move.

## Example 2: The use-after-move the compiler prevents

After the move, `consume` owned the buffer and freed it when it returned. Reading `payload[0]` afterwards would be a use-after-free in C; in Rust it is a compile error explaining where the value moved. The physical picture (one heap buffer, one owner) is exactly what the rule protects.
