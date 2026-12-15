# Exit codes and stderr

Make a CLI that checks a file of email addresses and exits with code 0 if all are valid, 1 if some are invalid (printing them to stderr), and 2 for usage or I/O errors. Keep the checking in a function you can test.

Specification:
- fn invalid_lines(text: &str) -> Vec<&str> returns the invalid entries, in order. Each line is trimmed first, and blank lines are skipped.
- An entry is valid when it contains @ and the part after the first @ contains a dot.
- main, written for you, reads the file named by the first argument, prints each invalid entry to stderr, and returns ExitCode 0, 1 or 2 as above.

Examples:
- invalid_lines("a@b.com\nnope\nx@y\n\n") is vec!["nope", "x@y"].

Edge cases: "  a@b.com  " is valid once trimmed, and invalid entries are returned trimmed. A file with only valid lines, or only blank ones, gives an empty Vec.

## Hints

- text.lines().map(str::trim).filter(|l| !l.is_empty()) gives the entries.
- split('@').nth(1) is the part after the first @, if there is one; is_some_and(|d| d.contains('.')) checks it.
- Keep the entries that are not valid.

## Explanation

Scripts and CI pipelines decide what to do next from the exit code, so "some data was invalid" (1) and "the tool could not run" (2) should be distinguishable, the same convention grep and many Unix tools use.
