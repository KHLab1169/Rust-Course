# Box a large value

Create a struct holding a [u8; 1_000_000] buffer, and show with std::mem::size_of that a Box of it is only pointer-sized. Move the Box into a function and back.

## Hints

- std::mem::size_of::<Big>() is one million; size_of::<Box<Big>>() is 8 on 64-bit.
- Box::new(Big { data: [0; 1_000_000] }) may use the stack briefly; vec![0u8; 1_000_000].into_boxed_slice() avoids that.
- Moving a Box moves only the pointer.

## Explanation

Boxing big values keeps moves cheap and avoids stack overflows, since the stack is usually only a few megabytes. A Box<[u8]> slice is two words (pointer and length) and lives entirely on the heap.

## Checklist

- Create a struct holding a [u8; 1_000_000] buffer, and show with std::mem::size_of that a Box of it is only pointer-sized
- Move the Box into a function and back
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
