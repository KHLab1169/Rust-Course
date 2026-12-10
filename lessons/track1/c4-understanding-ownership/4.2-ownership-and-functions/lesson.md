# Ownership and functions

Passing a value to a function moves or copies it just like assignment, and returning a value moves ownership back to the caller.

## Idea

Function calls follow the same ownership rules as assignment. Passing a `String` to a function **moves** it into the parameter: the function now owns it, and when the function ends the value is dropped, so the caller can no longer use it. Passing an integer **copies** it, and the caller keeps using its own.

Return values move ownership back out. A function that creates a `String` and returns it hands ownership to the caller; a function can also take ownership, use the value and give it back. That works, but threading every value in and out of functions (`let (s, len) = calculate_length(s);`) quickly becomes clumsy.

The usual solution is **borrowing**, the next lesson: pass a reference so the function can use the value without owning it. Taking ownership is still the right choice when the function genuinely needs to keep the value (storing it in a struct, sending it to another thread) or consume it (turning it into something else). A good guideline when designing functions: borrow (`&T`) to read, borrow mutably (`&mut T`) to modify in place, take by value (`T`) only to keep or consume.

## How

- Passing a non-Copy value moves it into the function.
- Returning a value moves ownership to the caller.
- `Copy` arguments are copied; the caller keeps its value.
- Take ownership only to keep or consume; otherwise borrow.
- The compiler tells you where a value moved if you use it afterwards.

## Common mistakes

**Taking `String` parameters for read-only functions.** Callers lose their values. Take `&str`.

**Returning tuples just to give values back.** Borrow instead.

**Forgetting that `store(v)` gives `v` away.** If you need it later, pass a reference or a clone.

## Key points

- Passing a value to a function moves or copies it, like assignment.
- Returning a value moves ownership to the caller.
- Take ownership only when the function keeps or consumes the value.
- Prefer borrowing for functions that just read or modify.
