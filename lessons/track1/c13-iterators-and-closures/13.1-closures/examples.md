# Examples for 13.1

## Worked example: Closures that capture

The compiler picks the least demanding way to capture each variable. Fn closures only read, FnMut closures change what they captured, and FnOnce closures may move a captured value out, so they can only be called once. move forces ownership into the closure, which threads need.

## Example 1: The three ways of capturing

Each closure captured as little as it needed: `add_bonus` only read `bonus`, the click counter mutated `clicks` (an FnMut), and `greet` took ownership of `name` with `move`. `make_adder` returns a closure that carries its own copy of `amount`. `sort_by_key` accepts an FnMut, so the closure could count how often it was called.

## Example 2: A closure that consumes its capture can only be called once

The closure moves `report` out of itself when it runs, so it implements only `FnOnce`, and the compiler rejects the second call, explaining that the closure cannot be called twice because it moves a captured variable. Borrowing (`println!("{report}")`) instead of moving would make it callable many times.
