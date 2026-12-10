# Recoverable errors with Result

Match on Ok and Err, match on different kinds of error, unwrap and expect, propagate errors with the ? operator, and use ? in main by returning Result.

## Idea

**`Result<T, E>`** is the enum for operations that can fail: `Ok(value)` on success, `Err(error)` on failure. Functions like `File::open` and `str::parse` return it, and because it is a type, the compiler makes sure callers deal with it; you cannot accidentally use a `Result` as if it were the value inside.

Handle it with `match`, matching `Ok` and `Err`, and even different **kinds** of error (`ErrorKind::NotFound` versus permission problems). Shortcuts: `unwrap()` returns the value or panics; `expect("message")` does the same with your message (prefer it); `unwrap_or(default)` and `unwrap_or_else(|e| ...)` substitute a value; `map` and `map_err` transform the success or error value.

The **`?` operator** is the workhorse for **propagating** errors. Placed after an expression returning `Result`, it gives the `Ok` value, or immediately returns the `Err` from the current function. That function must itself return a `Result` (or `Option`, for `?` on Options) with a compatible error type: `?` converts the error with `From` if needed. A chain of fallible steps then reads as a straight line: `let text = fs::read_to_string(path)?; let n: u32 = text.trim().parse()?;`. `main` can return `Result<(), Box<dyn Error>>` so `?` works there too.

## How

- `match result { Ok(v) => ..., Err(e) => ... }`; inspect `e.kind()` for io errors.
- `expect("why")` over `unwrap()`; `unwrap_or`, `unwrap_or_else`, `map`, `map_err`.
- `value?` returns early with the error; the function must return `Result`/`Option`.
- `?` converts error types via `From`; `Box<dyn Error>` accepts any error.
- `fn main() -> Result<(), Box<dyn std::error::Error>>` to use `?` in main.

## Common mistakes

**`unwrap()` on every Result.** Programs crash on ordinary problems. Propagate with `?` or handle the error.

**Matching deeply nested Results.** `?` keeps the code flat.

**Swallowing errors with `unwrap_or_default()` silently.** At least log what went wrong.

## Key points

- `Result<T, E>` is `Ok(value)` or `Err(error)`, checked by the compiler.
- `match` handles specific error kinds; `expect`, `unwrap_or`, `map_err` are shortcuts.
- `?` propagates errors, converting them with `From`.
- `main` can return `Result` so `?` works everywhere.
