# Examples for 12.4

## Worked example: Case-insensitive search and eprintln!

Run it with IGNORE_CASE=1 cargo run -- to poem.txt on macOS and Linux, or set $Env:IGNORE_CASE=1 first in PowerShell. Errors printed with eprintln! still show in the terminal when you redirect results to a file with > output.txt, which is exactly what users expect.

## Example 1: Both searches, tested, and a config that reads the environment

The case-insensitive search found "Rust:" too, and `to_lowercase` handled the accented capital É, which ASCII-only lowercasing would miss. Passing the environment value into the constructor makes the configuration testable without changing the real environment, which matters because tests run in parallel.

## Example 2: stdout for results, stderr for errors

`env::var` returned an error for an unset variable, and `is_ok()` turned the IGNORE_CASE lookup into a boolean. Error and warning lines went to standard error; with `> results.txt` they would stay on the screen while only the two result lines and the first status line went to the file.
