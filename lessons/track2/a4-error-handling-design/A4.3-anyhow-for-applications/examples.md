# Examples for A4.3

## Worked example: An application main with context

anyhow::Error holds any error plus a chain of context messages, which is ideal at the top of an application where you mostly report errors. Use thiserror for libraries so callers can match, and anyhow in binaries where you just need good messages.

## Example 1: An application main with context

Each layer added context, so a failure reads from intent to root cause: "invalid settings in typo.ini: line 1: workers must be a number: invalid digit found in string". `context` turned the missing `workers` Option into an error, `bail!` and `ensure!` created ad-hoc errors, and `downcast_ref` on the root cause identified the missing file as an I/O problem.

## Example 2: What returning the error from main looks like

Because `main` returns `anyhow::Result`, the error was printed automatically as "Error:" followed by the top-level context and a "Caused by:" list down to the environment variable problem, and the process exited with a non-zero code. No manual formatting was needed.
