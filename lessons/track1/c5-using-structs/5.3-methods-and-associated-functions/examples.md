# Examples for 5.3

## Worked example: Rectangle with methods

&self is short for self: &Self. Rust adds the & or &mut for you when you call a method, so big.grow(5) borrows big mutably without you writing &mut big. Associated functions without self, like square, are called with Type::name and are often used as constructors.

## Example 1: Rectangle with methods and constructors

`new` and `square` are associated functions called with `::`. `area` and `can_hold` borrow with `&self`, `scale` needs `&mut self` (so `big` is declared `mut`), and `into_square` takes `self` by value, consuming `small`, which cannot be used afterwards. Every call site uses the same dot syntax.

## Example 2: Calling a &mut self method on an immutable binding

`increment` takes `&mut self`, which requires a mutable binding, and `counter` was declared without `mut`. The compiler suggests `let mut counter`. The method's signature makes its side effect visible, and the compiler enforces it.
