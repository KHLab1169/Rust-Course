# Advanced types and functions

Type aliases, the never type, dynamically sized types and the Sized bound, function pointers versus closures, and returning closures with impl Fn or Box<dyn Fn>.

## Idea

A few more type-system tools round out the language. A **type alias** (`type Kilometers = i32;` or `type Result<T> = std::result::Result<T, MyError>;`) gives an existing type a shorter or clearer name; unlike a newtype, it is the *same* type, with no extra safety. Aliases shine for long types such as `Box<dyn Fn() + Send + 'static>`.

The **never type**, `!`, is the type of expressions that never produce a value: `panic!`, `loop` without `break`, `continue`, `return`, `process::exit`. Because `!` can stand in for any type, a `match` arm can be `Err(_) => continue` while the others produce numbers. **Dynamically sized types** (DSTs) like `str`, `[T]` and `dyn Trait` have no size known at compile time, so they always sit behind a pointer (`&str`, `Box<[T]>`, `&dyn Trait`). Generic parameters have an implicit `Sized` bound; `T: ?Sized` relaxes it to accept DSTs behind references.

Functions are values too. A **function pointer** type `fn(i32) -> i32` refers to a named function and can be passed around; closures that capture nothing coerce to it, and fn pointers implement all three `Fn` traits. To **return closures**, use `impl Fn(...)` (one concrete closure type) or `Box<dyn Fn(...)>` (when different branches return different closures).

## How

- `type Name = LongType;` for readability; same type, no safety (unlike newtypes).
- `!` for diverging expressions; it coerces to any type.
- DSTs (`str`, `[T]`, `dyn Trait`) live behind pointers; `T: ?Sized` accepts them.
- `fn(A) -> B` function pointers; pass named functions or non-capturing closures.
- Return closures with `impl Fn` or `Box<dyn Fn>`.

## Common mistakes

**Using an alias for type safety.** Aliases are interchangeable with the original; use a newtype for safety.

**`impl Fn` with several closures.** Box them as `dyn Fn`.

**Forgetting `?Sized` when a generic should accept `str` or slices.** The implicit `Sized` bound rejects them.

## Key points

- Type aliases rename types without creating new ones.
- `!` is the type of diverging expressions and fits anywhere.
- DSTs live behind pointers; `?Sized` relaxes the default bound.
- `fn` pointers, `impl Fn` and `Box<dyn Fn>` pass and return behaviour.
