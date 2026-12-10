# Ownership, moves and clones

The three ownership rules, the stack and the heap, how String differs from a string literal, why assigning a String moves it, clone for deep copies, and Copy types.

## Idea

**Ownership** is how Rust manages memory without a garbage collector and without manual `free`. Three rules: every value has exactly one **owner** (a variable); there is only one owner at a time; when the owner goes out of scope, the value is **dropped** and its memory freed. The compiler checks these rules at compile time, so they cost nothing at run time.

The rules matter most for data on the **heap**. A `String` is three words on the stack (a pointer, a length and a capacity) pointing at text stored on the heap. If `let s2 = s1;` copied only those three words, both variables would point at the same heap memory and both would try to free it. Rust's answer is the **move**: after `let s2 = s1;`, `s1` is no longer valid, ownership has moved to `s2`, and using `s1` is a compile error. Nothing is copied on the heap; only the three stack words move.

When you really want two independent copies, ask for one with **`.clone()`**, which duplicates the heap data (and is visibly a potentially costly operation). Simple values that live entirely on the stack, like integers, floats, booleans, chars and tuples of them, implement the **`Copy`** trait: assignment copies them and both variables stay usable, because copying a few bytes is cheap and there is nothing to free twice.

## How

- One owner per value; the value is dropped when its owner's scope ends.
- `let b = a;` moves heap-owning types (`String`, `Vec`, `Box`): `a` becomes unusable.
- `.clone()` makes a deep copy explicitly.
- `Copy` types (integers, floats, bool, char, tuples/arrays of Copy) are copied, not moved.
- String literals (`&str`) are references to fixed text, not owned heap strings.
- A few methods you will meet in this chapter's examples, all covered again in chapter 8: `s.push_str(", world")` and `s.push('!')` add to the end of a String, `s.to_uppercase()` returns a new upper-case String, `s.len()` counts bytes, `text.split_whitespace()` hands out the words one at a time for a `for` loop, `text.chars()` hands out the characters, and adding `.count()` (`text.chars().count()`) counts what was handed out.
- A `Vec` is a growable list that owns its items on the heap, the way a String owns its text: `let mut scores = vec![10, 20, 30];` makes one, `scores.push(40);` adds to the end, and `scores[0]` reads the first item. Chapter 8 covers vectors in full; here they show ownership with more than one value.

## Common mistakes

**Cloning everything to silence the compiler.** It works but hides design problems and costs time. Borrow instead (lesson 4.3).

**Thinking a move copies data.** Only the small stack part moves; the heap data stays where it is.

**Expecting `String` to behave like an integer.** Heap-owning types move; `Copy` types copy.

## Key points

- Every value has one owner and is dropped when the owner goes out of scope.
- Assigning a heap-owning value moves it; the old variable becomes invalid.
- `.clone()` copies deeply and explicitly.
- `Copy` types (simple stack values) are copied instead of moved.
