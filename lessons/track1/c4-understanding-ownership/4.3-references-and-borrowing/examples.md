# Examples for 4.3

## Worked example: Shared and mutable borrows

At any moment you can have either one mutable reference or any number of shared ones, never both. This rule stops data races at compile time. A borrow lasts until its last use, not until the end of the block, which is why r3 is allowed above.

## Example 1: Shared and mutable borrows in practice

Two shared references read the string at the same time. Once their last use had passed, the mutable borrows for `add_exclamation` were allowed, and the caller still owns `message` throughout. `*counter += 1` writes through the mutable reference to change the caller's variable.

## Example 2: Reading and writing at the same time

`first` borrows into the vector, then `push` needs a mutable borrow while `first` is still used afterwards. The compiler refuses, and for a real reason: pushing may reallocate the vector's buffer, which would leave `first` pointing at freed memory. Moving the `println!` above the `push` makes it compile.
