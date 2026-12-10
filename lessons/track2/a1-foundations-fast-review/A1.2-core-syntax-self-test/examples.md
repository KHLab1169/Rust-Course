# Examples for A1.2

## Worked example: Everything in one small program

Borrowing the slice keeps data usable after the call, the tuple return gives several values at once, and &n in the for pattern copies each i32 out of its reference.

## Example 1: Everything in one small program

The program touches every core idea: borrowing slices of `input` as map keys, `?` with `ok_or` and `map_err` for errors, `entry` with a mutable reference, `if` as an expression, a lifetime tying the result of `best` to the map, and an explicit conversion before dividing. Bad lines become errors instead of crashes.

## Example 2: Three classic mistakes in one function

The compiler stops at the first problem: the return type `&str` has no input reference to borrow from, so it asks for a lifetime. Underneath are two more: `names[0]` tries to move a String out of a vector, and returning `&best` would point at a local that dies. The idiomatic version takes `&[String]` and returns `Option<&str>`.
