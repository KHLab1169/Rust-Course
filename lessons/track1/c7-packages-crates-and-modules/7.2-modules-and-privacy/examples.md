# Examples for 7.2

## Worked example: A restaurant module tree

Everything is private to its parent module unless marked pub, and making a module pub does not make its contents pub. Because Breakfast has a private field, code outside the module can only create one through a constructor like summer, which lets the module keep its rules.

## Example 1: A restaurant module tree with privacy

The private helper `seat_estimate` is used inside its module but invisible outside. `Breakfast` is public with one public and one private field, so outside code can change the toast but cannot create a breakfast directly or pick the fruit; it must use `Breakfast::summer`. The enum's variants are public automatically.

## Example 2: Touching a private item from outside

`balance` is a private field, so code outside the `bank` module cannot set it, and the compiler says so. That is the point: the only way to change a balance should be through methods that enforce the rules (deposits, withdrawals), and privacy makes that guarantee checkable by the compiler.
