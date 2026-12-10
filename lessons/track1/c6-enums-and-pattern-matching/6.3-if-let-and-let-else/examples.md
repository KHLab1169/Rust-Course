# Examples for 6.3

## Worked example: Shorter matches

if let trades the exhaustiveness check of match for less code. let...else keeps the happy path unindented, which reads well when a function needs several values that might be missing.

## Example 1: if let, let-else and while let

In `parse_setting`, each let-else either binds a value for the rest of the function or returns an error, so the success path stays flat. `if let` handled the one case of interest with an `else`. `while let` popped tasks until `pop` returned `None`, which ended the loop.

## Example 2: The else of let-else must leave

If parsing fails, there is no value for `p`, so the `else` block must not fall through; the compiler requires it to diverge (return, break, continue or panic). Returning the default from inside the `else` (`return 8080;`) fixes it.
