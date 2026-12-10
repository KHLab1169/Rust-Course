# Examples for 15.2

## Worked example: MyBox and a custom Drop

Deref coercion lets the compiler insert as many deref calls as needed to match a parameter type, which is why &String works where &str is expected. You cannot call c.drop() yourself; std::mem::drop(c) takes ownership and lets the normal Drop run.

## Example 1: MyBox with Deref, and a custom Drop

`*x` works because MyBox implements Deref. Passing `&name` to a function expecting `&str` triggered two automatic derefs, and calling `name.len()` found String's method through Deref too. `drop(b)` closed B early; at the end of `main`, the remaining values were dropped in reverse order: C, then A.

## Example 2: Calling drop as a method

Calling the destructor directly is refused ("explicit destructor calls not allowed"), because Rust would call it again when `g` goes out of scope, freeing the same resource twice. The compiler suggests `drop(g)`, which takes ownership so the automatic call never happens.
