# Tuples and arrays

Group values of different types in a tuple and read them by destructuring or with .0, and store a fixed number of same-type values in an array.

## Idea

**Compound types** group several values. A **tuple** holds a fixed number of values of possibly different types: `let point: (i32, f64, char) = (3, 1.5, 'x');`. Read the parts by **destructuring** (`let (x, y, z) = point;`) or by position with `.0`, `.1`, `.2`. The empty tuple `()` is called **unit**: it is the value of expressions that return nothing, such as a function with no return value. Functions often return tuples to give back several results at once.

An **array** holds a fixed number of values of the **same** type, stored next to each other: `let days = ["Mon", "Tue", "Wed"];` has type `[&str; 3]`; the length is part of the type. `[0; 5]` creates five zeros. Arrays live on the stack and are ideal when the size is known and fixed (the months of the year, a 3×3 grid). When the size changes at run time, use a `Vec` (chapter 8).

Indexing an array is **bounds-checked**: `days[10]` does not read random memory, as it might in C; it panics with a clear message. When an index may be out of range, `days.get(10)` returns an `Option` (`None` instead of a panic). Iterate with `for day in days` or `for (i, day) in days.iter().enumerate()`.

## How

- Tuples: `(a, b, c)`; `let (x, y, _) = t;`; `t.0`; `()` is unit.
- Arrays: `[1, 2, 3]` of type `[i32; 3]`; `[value; n]` repeats.
- `arr.len()`, `arr[i]` (panics if out of range), `arr.get(i)` (returns Option).
- Iterate with `for x in arr` or `.iter().enumerate()`.
- Use `Vec` when the length is not fixed.

## Common mistakes

**Using an array when the size changes.** Arrays have a fixed length. Use `Vec`.

**Indexing with user-provided numbers.** Use `.get()` and handle `None`.

**Long tuples.** `(String, i32, f64, bool, u8)` is unreadable. Use a struct with named fields.

## Key points

- Tuples group fixed values of different types; `()` is unit.
- Arrays hold a fixed number of same-typed values; the length is part of the type.
- Indexing is bounds-checked: a panic instead of undefined behaviour.
- `.get()` returns an Option for safe access.
