# Examples for 20.3

## Worked example: Aliases, never, fn pointers and returned closures

The never type ! is the type of expressions that never produce a value, such as panic!, continue and loop without break, which is why they fit in any match arm. str and dyn Trait have no size known at compile time, so they always live behind a pointer; generic functions assume Sized unless you write ?Sized.

## Example 1: Aliases, never, fn pointers and returned closures

`Kilometers` mixed freely with `u32` because an alias is not a new type. `continue` fit in a `match` arm expecting a number because `!` coerces to anything. `apply` took both a named function and a non-capturing closure as `fn` pointers. `make_op` returned different closures boxed behind one alias, and `?Sized` let `show` accept `str` and a slice.

## Example 2: A function can't return different closure types as impl Fn

Every closure has its own unique type, and `impl Fn` promises one single concrete type, so two different capturing closures in two branches don't fit (closures that capture nothing would quietly coerce to the same `fn` pointer type); the compiler points out that no two closures have the same type and suggests boxing them. `Box<dyn Fn(i32) -> i32>` erases the types and works.
