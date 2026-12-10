# Examples for 13.3

## Worked example: minigrep with iterators

main now calls Config::build(env::args()) directly. Taking the iterator by value means the Strings move into Config, so the clone calls are gone. The book's benchmark shows the iterator version as fast as the loop; this is what "zero-cost abstraction" means.

## Example 1: Config from an iterator, search as a filter chain

`build` takes ownership of each argument from the iterator, so nothing is cloned, and `ok_or` with `?` turns a missing argument into a specific error. In the real program, `main` calls `Config::build(env::args(), env::var("IGNORE_CASE").is_ok())`. `search` is now one readable expression.

## Example 2: A loop and an iterator chain do the same work

Both versions find the same lines, and the iterator version runs about as fast as the loop. (This example is built without optimisations; in a release build the compiler typically produces near-identical machine code for both.) Timings vary, so only the comparisons are printed. For real measurements, use a benchmark harness like criterion in release mode.
