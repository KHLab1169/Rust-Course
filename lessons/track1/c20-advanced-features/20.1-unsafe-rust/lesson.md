# Unsafe Rust

The five unsafe superpowers, raw pointers, calling unsafe functions, building a safe abstraction like split_at_mut, extern functions, mutable statics, and why unsafe blocks should be small and documented.

## Idea

Rust's safety checks are conservative: some correct programs cannot be proven safe by the compiler. **`unsafe`** blocks let you do five extra things, the "unsafe superpowers": dereference a **raw pointer**, call an **unsafe function** (including foreign C functions), access or modify a **mutable static** variable, implement an **unsafe trait** (like `Send`), and access fields of a **union**. Everything else, including the borrow checker, stays in force inside `unsafe`.

`unsafe` does not mean "dangerous code" so much as "**the programmer**, not the compiler, **guarantees** these rules": no null or dangling pointer dereferences, no data races, no aliasing a `&mut`. Get it wrong and the program has **undefined behaviour**, which can corrupt memory silently. So keep unsafe blocks tiny, and document each with a `// SAFETY:` comment explaining why the rules hold.

The key technique is a **safe abstraction**: wrap the unsafe code in a function with a safe signature whose checks guarantee the unsafe part is sound. The standard library's `split_at_mut` is the classic example: borrowing two non-overlapping halves of a slice mutably at once is safe, but the borrow checker cannot see that they don't overlap, so it uses raw pointers internally, after asserting the split point is in bounds. Callers get a safe function; the unsafety is contained and reviewed in one place.

## How

- Raw pointers: `*const T`, `*mut T`; creating them is safe, dereferencing needs `unsafe`.
- `unsafe { ... }` blocks for the five superpowers only; borrow checking still applies.
- `unsafe fn` for functions with preconditions the caller must uphold.
- Write `// SAFETY:` comments explaining why each block is sound.
- Wrap unsafe code in safe functions with checks; prefer existing safe APIs.

## Common mistakes

**Large unsafe blocks.** Keep them minimal so the risky part is easy to review.

**Unsafe without a SAFETY comment.** The next reader cannot check your reasoning.

**Reaching for unsafe to fix borrow errors.** Usually a safe restructuring exists (or a std function like `split_at_mut`).

## Key points

- `unsafe` unlocks five superpowers; the borrow checker still applies.
- The programmer guarantees soundness; mistakes are undefined behaviour.
- Wrap unsafe code in small, checked, safe abstractions.
- Document every unsafe block with a SAFETY comment.
