# A counting macro with internal rules

Write count!, which counts its arguments at compile time with an internal rule, then use it in fixed_list!, which builds an array whose type is [i32; count!(...)].

Specification:
- count!(a, b, c) expands to 3usize, as a constant expression. count!() is 0. A trailing comma is allowed.
- It uses an internal rule, (@one $x:tt) => (1usize), to turn each argument into 1.
- fixed_list![x, y, ...] expands to a block that declares let arr: [i32; count!(...)] = [x, y, ...]; and returns arr.

Examples:
- const N: usize = count!(a, b, c, d); makes N 4.
- fixed_list![10, 20, 30] is an array of type [i32; 3].

Edge cases: count! counts token trees, so count!((a, b), c) is 2.

## Hints

- An internal rule like (@one $x:tt) => (1usize) turns each item into 1.
- count!($($x:tt),*) => (0usize $(+ count!(@one $x))*)
- The result is a constant expression, so it can be an array length.

## Explanation

Internal rules beginning with @ are a convention for helper patterns callers are not meant to use. Because count! expands to a constant expression, it works anywhere a compile-time number is needed.
