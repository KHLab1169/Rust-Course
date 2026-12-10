# Environment variables and standard error

Add a case-insensitive search controlled by the IGNORE_CASE environment variable, and print errors with eprintln! so they go to standard error.

## Idea

The last feature is an option: **case-insensitive** search, controlled by an **environment variable**. Environment variables suit settings that should persist across many runs without retyping a flag: `IGNORE_CASE=1 cargo run -- to poem.txt`. **`env::var("IGNORE_CASE")`** returns a `Result`: `Ok(value)` if set, `Err` if not; `.is_ok()` turns that into "is it set at all?". The value is read once in `Config::build` and stored in an `ignore_case: bool` field, so `run` does not depend on the environment.

`search_case_insensitive` lowercases the query and each line before comparing (`to_lowercase` returns a new String, which handles Unicode correctly, unlike ASCII-only tricks). It gets its own test first, like `search`.

The program also separates its two output streams properly. Results go to **standard output** with `println!`, and error messages to **standard error** with **`eprintln!`**. That way `minigrep body poem.txt > results.txt` writes only results to the file while errors still appear on the screen, and a pipeline does not silently pass error text to the next program. This is a convention every command-line tool should follow.

## How

- `env::var("NAME")` → `Result<String, VarError>`; `.is_ok()` for a flag.
- Read the environment once in `Config::build`; store the result in the config.
- `search_case_insensitive`: lowercase query and line with `to_lowercase()`.
- Results with `println!` (stdout), errors with `eprintln!` (stderr).
- Test with redirection: `cargo run -- x poem.txt > out.txt` keeps errors visible.

## Common mistakes

**Reading environment variables deep inside the logic.** Read them once into the config; it keeps code testable.

**ASCII-only case folding.** Use `to_lowercase()` for real text.

**Printing errors with `println!`.** They pollute redirected output. Use `eprintln!`.

## Key points

- `env::var(...).is_ok()` turns an environment variable into a flag.
- Store settings in the config; keep logic independent of the environment.
- `to_lowercase` gives Unicode-aware case-insensitive matching.
- Results to stdout, errors to stderr.
