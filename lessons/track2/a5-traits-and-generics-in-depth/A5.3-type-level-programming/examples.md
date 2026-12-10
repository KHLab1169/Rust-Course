# Examples for A5.3

## Worked example: Typestate and const generics

PhantomData lets a type carry a state parameter without storing anything, so the state check costs nothing at run time. Const generics put numbers in types, so a 2x3 matrix and a 3x2 matrix are different types and a mismatched multiplication fails to compile.

## Example 1: Units, typestate and const generics

`Length<Meters>` and `Length<Feet>` are different types, so feet had to be converted before adding, yet a Length is just 8 bytes: the unit costs nothing at run time. The timer's state lives in its type (`start` only exists when idle, `stop` only when running), and `Idle` is zero-sized. The matrix dimensions are checked by the compiler.

## Example 2: Mismatched matrix dimensions don't compile

Multiplying a 2×3 matrix by another 2×3 matrix is mathematically invalid, and because the dimensions are const generic parameters, the compiler rejects it: it expected a matrix with 3 rows and found one with 2. In most languages this is a run-time panic or a wrong answer.
