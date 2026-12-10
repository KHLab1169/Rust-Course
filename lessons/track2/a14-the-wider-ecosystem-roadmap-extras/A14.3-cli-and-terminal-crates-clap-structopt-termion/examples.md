# Examples for A14.3

## Worked example: A clap derive CLI (structopt's successor)

structopt pioneered deriving a parser from a struct; clap 3 adopted the idea, and structopt's own README now points to clap's derive API. Doc comments become the --help text, and ValueEnum restricts an option to known values with a helpful error. For terminal control, termion is small but Unix-only; crossterm works on Windows too and is what ratatui uses by default.

## Example 1: Exit codes and colour decided once

When this runs with its output captured (as here), `is_terminal()` is false and no escape codes are printed, which is exactly what a log file or a test wants. grep uses the same exit-code convention: 0 found, 1 not found, 2 error.
