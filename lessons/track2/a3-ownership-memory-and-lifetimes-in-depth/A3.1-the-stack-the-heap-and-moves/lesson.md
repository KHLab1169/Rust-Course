# The stack, the heap and moves

What lives on the stack and what on the heap, the size of common types, what a move physically does, and how to measure it with size_of.

## Idea

Knowing where data lives makes ownership feel physical. The **stack** holds each function's local variables in a frame that is pushed on call and popped on return: allocation is just moving a pointer, so it is extremely fast, but sizes must be known at compile time. The **heap** holds data whose size is decided at run time or that must outlive a function call; allocating there means asking the allocator for memory and later freeing it.

Common types have small, fixed **stack** parts. A `String` or `Vec<T>` is three words (pointer, capacity, length: 24 bytes on 64-bit) pointing at a heap buffer; a `&str` or `&[T]` is two words (pointer, length); `Box<T>` and `&T` are one word; `Option<Box<T>>` and `Option<&T>` are also one word thanks to the **niche optimisation** (null means None). `std::mem::size_of` tells you.

A **move** copies only the stack part (those few words) and marks the old variable as unusable; the heap data never moves. That is why moving a huge `Vec` is cheap, and why using the old variable is forbidden: two owners of one buffer would free it twice. **Drop** runs when the owner goes out of scope, freeing heap memory deterministically, without a garbage collector.

## How

- Stack: fixed-size locals, fast push/pop; heap: run-time-sized or long-lived data.
- `size_of::<T>()`: String/Vec = 24, &str/&[T] = 16, Box/& = 8 bytes on 64-bit.
- Moves copy the stack part; heap buffers stay put.
- `Option<Box<T>>`/`Option<&T>` cost nothing extra (niche optimisation).
- Drop frees deterministically at the end of scope.

## Common mistakes

**Assuming moves are expensive.** They copy a few words; the heap stays put.

**Boxing small values for "performance".** It adds an allocation and an indirection.

**Large arrays on the stack** (`[u8; 10_000_000]`). They can overflow the stack; use `Vec` or `Box<[T]>`.

## Key points

- Stack frames are fast and fixed-size; the heap holds run-time-sized data.
- String/Vec are 24-byte headers pointing at heap buffers.
- Moves copy headers; the old variable becomes invalid.
- Drop frees deterministically; niche optimisation makes `Option<Box<T>>` free.
