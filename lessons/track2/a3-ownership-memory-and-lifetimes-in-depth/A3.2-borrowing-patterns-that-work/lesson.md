# Borrowing patterns that work

Split borrows of struct fields, getting values out of &mut with mem::take and mem::replace, avoiding clones with Cow, and restructuring code when the borrow checker objects.

## Idea

Some borrowing situations come up constantly; knowing the patterns avoids most fights with the borrow checker. **Split borrows**: the compiler tracks struct fields separately, so you can borrow `self.items` mutably while reading `self.limit`, as long as you access the fields directly rather than through methods that borrow all of `self`. Destructuring (`let Self { items, limit } = self;`) makes this explicit.

**Getting a value out of a `&mut`**: you cannot move out of a borrowed place, but you can swap something in. `std::mem::take(&mut x)` replaces `x` with its `Default` value (an empty Vec or String) and returns the old one; `mem::replace(&mut x, new)` puts in a value you choose; `mem::swap` exchanges two. `Option::take()` is the same idea for options. These are the standard way to move out of fields, transform state machines, or reuse buffers.

**Avoiding clones**: `Cow<'a, str>` (clone on write) holds either a borrowed `&str` or an owned `String`, and only allocates when a change is actually needed, ideal for functions that usually return their input unchanged (escaping, normalising). **Iterating while modifying**: collect what you need first, use `retain`, or iterate over indices; the borrow checker is right that changing a collection while iterating over it is dangerous.

## How

- Borrow disjoint fields separately; destructure `self` to make it obvious.
- `mem::take(&mut x)` (leaves Default), `mem::replace(&mut x, v)`, `mem::swap(&mut a, &mut b)`, `option.take()`.
- `Cow<'a, str>`: `Cow::Borrowed(s)` when unchanged, `Cow::Owned(new)` when changed.
- Modify collections with `retain`, `iter_mut`, or a collect-then-apply pass.
- Clone only when you truly need two owners.

## Common mistakes

**Calling a `&mut self` method while holding a field borrow.** Access fields directly, or destructure.

**Cloning to get a value out of `&mut`.** Use `mem::take`/`replace` or `Option::take`.

**Always returning `String` from transformation functions.** `Cow` avoids allocating when nothing changes.

## Key points

- The compiler tracks disjoint field borrows; destructure to use them.
- `mem::take`, `mem::replace`, `mem::swap` and `Option::take` move values out of `&mut`.
- `Cow` borrows when possible and allocates only on change.
- Prefer these patterns to reflexive cloning.
