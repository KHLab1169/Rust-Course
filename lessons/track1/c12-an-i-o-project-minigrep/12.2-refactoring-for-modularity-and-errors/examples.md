# Examples for 12.2

## Worked example: Config, run and a thin main

main now only wires things together, so everything worth testing sits in the library. The match on Config::build prints the problem and exits; the book writes the same step with unwrap_or_else and a closure, which lesson 13.1 explains. process::exit(1) ends the program with a non-zero status so scripts can tell it failed.

## Example 1: Config, run and a thin main

`Config::build` turned a missing argument into a clear message instead of a panic, and `run` propagated the missing-file error with `?`, which `main` reported and turned into exit code 1. `main_with` stands in for `main` so three runs fit in one example; the real program calls `process::exit(1)`.

## Example 2: The same pieces with match and process::exit

The `Err` arm prints to standard error and calls `process::exit`, which never returns (its type is `!`). So that arm doesn't need to produce a Config, and `config` is a plain `Config` afterwards. The book writes the same step with `unwrap_or_else` and a closure; lesson 13.1 explains closures and that shorter form.
