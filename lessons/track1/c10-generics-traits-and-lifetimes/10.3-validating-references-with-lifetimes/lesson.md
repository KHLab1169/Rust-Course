# Validating references with lifetimes

Why dangling references are rejected, lifetime annotations in function signatures, structs that hold references, the three elision rules, and the static lifetime.

## Idea

Every reference has a **lifetime**: the part of the program during which it is valid. Usually the compiler infers lifetimes and you never see them. The **borrow checker** compares lifetimes to guarantee that no reference outlives the data it points to, which is how Rust rules out dangling references entirely.

Sometimes the compiler needs help. In `fn longest(x: &str, y: &str) -> &str`, the returned reference comes from either `x` or `y`, and the compiler cannot know which, so it cannot check callers. **Lifetime annotations** describe the relationship: `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str` says the result may be used only while both inputs are still alive: no longer than the shorter-lived one. Annotations do not change how long anything lives; they **describe** constraints so the compiler can check them at every call site. A caller that uses the result after one of the inputs has been dropped is rejected.

Structs that **hold references** need annotations too: `struct Excerpt<'a> { part: &'a str }` means an Excerpt cannot outlive the text it borrows from. Three **elision rules** let you omit annotations in the common cases (one input reference, or a method with `&self`), which is why most functions never show them. The special lifetime `'static` means "valid for the whole program", the lifetime of string literals.

## How

- Annotate when a returned reference could come from several inputs: `fn f<'a>(x: &'a T, y: &'a T) -> &'a T`.
- Annotations describe relationships; they never extend a value's life.
- Structs holding references: `struct S<'a> { field: &'a str }`.
- Elision covers one-input functions and `&self` methods.
- `'static`: valid for the entire program (literals); don't add it to silence errors.

## Common mistakes

**Adding `'static` to make errors go away.** It usually just moves the error. Fix the ownership instead (often by returning an owned value).

**Thinking annotations change lifetimes.** They only describe constraints.

**Structs full of references early on.** Owned fields (`String`) avoid lifetime parameters entirely.

## Key points

- Lifetimes are the scopes during which references are valid.
- Annotations relate the lifetimes of inputs and outputs for the borrow checker.
- Structs holding references need lifetime parameters.
- Elision hides annotations in common cases; `'static` lasts the whole program.
