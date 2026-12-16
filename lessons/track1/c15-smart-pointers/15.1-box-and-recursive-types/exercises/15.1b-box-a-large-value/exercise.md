# Box a large value

Create a struct holding a [u8; 100_000] buffer, and show with std::mem::size_of that a Box of it is only pointer-sized. Move the Box into a function and back.

## Hints

- std::mem::size_of::<Big>() is 100000; size_of::<Box<Big>>() is 8 on 64-bit.
- Box::new(Big { data: [0; 100_000] }) builds the value on the stack first, then moves it to the heap. That is fine at this size; for a buffer of many megabytes, vec![0u8; n].into_boxed_slice() avoids the stack.
- Moving a Box moves only the pointer.

## Explanation

Boxing big values keeps moves cheap and avoids stack overflows, since the stack is usually only a few megabytes. A Box<[u8]> slice is two words (pointer and length) and lives entirely on the heap.

## Checklist

- Create a struct holding a [u8; 100_000] buffer, and show with std::mem::size_of that a Box of it is only pointer-sized
- It prints 100000 for the struct and 8 for the Box on a 64-bit computer
- Move the Box into a function and back
- cargo build shows no warnings
- cargo clippy has nothing to report
