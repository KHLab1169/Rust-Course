# References and borrowing

Borrow a value with & without taking ownership, change it through &mut, the rule of one mutable or many shared references, and why dangling references cannot exist.

## Idea

A **reference** lets you use a value without owning it. `&s` creates a shared reference (a **borrow**); a function parameter `text: &String` (or better `&str`) receives it, and the caller keeps ownership: nothing is moved and nothing is dropped when the function returns. To modify a borrowed value, use a **mutable reference**, `&mut s`, which requires the variable itself to be `mut`.

The **borrowing rules**, checked at compile time, are what make Rust memory-safe and free of data races: at any moment you can have **either** any number of shared references (`&T`) **or** exactly one mutable reference (`&mut T`), never both; and references must always be **valid**, never outliving the value they point to. "Many readers or one writer" means no part of the program can change data while another part is reading it.

The rules apply to where references are actually used, not to where they are written (this is called non-lexical lifetimes): a shared reference's borrow ends after its last use, so you can create a mutable reference afterwards in the same scope. And because a reference can never outlive its value, **dangling references** are impossible: returning a reference to a local variable is a compile error.

## How

- `&value` borrows immutably; `&mut value` borrows mutably (the variable must be `mut`).
- Many `&T` at once, or one `&mut T`, never both at the same time.
- A borrow lasts until the reference's last use.
- Use `*r` to read or write through a reference when needed (`*count += 1`).
- Functions that only read take `&T`; functions that modify take `&mut T`.

## Common mistakes

**Holding a reference while modifying the collection.** Finish using the reference first, or copy the value out.

**Trying to return a reference to a local variable.** The value dies at the end of the function. Return the owned value.

**Adding `&mut` everywhere.** Use shared references unless you need to modify.

## Key points

- References borrow without taking ownership.
- Either many shared references or one mutable reference at a time.
- Borrows end at their last use.
- References can never dangle; the compiler guarantees it.
