# Examples for 8.1

## Worked example: Working with Vec

You cannot push to a vector while holding a reference to one of its elements, because pushing might move the whole vector to a bigger block of memory and leave the reference dangling. The borrow checker catches this at compile time.

## Example 1: Building, reading and changing a Vec

`&mut scores` gave mutable references, so `*s = ...` changed each element in place. After sorting in descending order, `pop` removed from the end (the lowest scores) until one was 90 or more, which was pushed back. The enum let one vector hold integers, text and empty cells.

## Example 2: Indexing past the end panics; get does not

`get` returned `None` and the program handled it gracefully. Direct indexing with the same out-of-range position panicked with the length and the index in the message. Choose `get` when a missing element is a normal situation, and indexing when it would indicate a bug.
