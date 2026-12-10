# Improving minigrep and iterator performance

Take ownership of the argument iterator in Config::build instead of cloning, rewrite search as a filter chain, and why iterators compile to the same machine code as loops.

## Idea

With closures and iterators, minigrep gets cleaner. `Config::build` used to take `&[String]` and **clone** the query and file path, because it could not take ownership of strings inside a borrowed slice. Instead, it can take the **argument iterator itself**: `fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str>`. Calling `args.next()` hands over owned Strings directly, skipping the program name and returning a clear error when an argument is missing (`match args.next() { Some(arg) => arg, None => return Err(...) }`). No clones, and `main` passes `env::args()` straight in.

`search` becomes a single expression: `contents.lines().filter(|line| line.contains(query)).collect()`. It says what it does, has no mutable state, and is easier to change (adding `.map(str::trim)` or making it lazy is one step).

Is the iterator version slower? The Book benchmarks it, and the answer is no: iterators are a **zero-cost abstraction**. The compiler inlines the closures and adaptors and often produces exactly the machine code of the hand-written loop, sometimes better, because it can drop bounds checks and unroll loops. Write the clear version, and measure if performance matters.

## How

- `fn build(mut args: impl Iterator<Item = String>)`; call `args.next()` for each argument.
- `args.next();` first to skip the program name.
- Return `Err` when `next()` is `None`; no indexing, no cloning.
- `search` as `lines().filter(...).collect()`.
- Benchmark in release mode before assuming loops are faster.

## Common mistakes

**Cloning out of a borrowed slice of arguments.** Take the iterator and own the values.

**Assuming loops beat iterators.** Measure in release mode; usually they are equal.

**Benchmarking debug builds.** Optimisations change everything; use `--release`.

## Key points

- Taking `impl Iterator<Item = String>` lets `build` own arguments without cloning.
- `next()` with `ok_or` and `?` gives clear errors for missing arguments.
- Filter chains express search logic in one line.
- Iterators are zero-cost: as fast as hand-written loops.
