# AsRef for flexible inputs

Write count_lines, generic over AsRef<Path>, and show it accepting a &str, a String and a PathBuf.

Specification:
- fn count_lines<P: AsRef<Path>>(path: P) -> std::io::Result<usize> reads the file at path and returns its number of lines.
- An error reading the file is returned as it is.
- main writes a small file, counts its lines through a &str, a String and a PathBuf, and removes it.

Examples:
- A file containing "a\nb\nc\n" has 3 lines.

Edge cases: a last line without a newline still counts: "a\nb" has 2 lines. An empty file has 0. A missing file is an Err of kind NotFound.

## Hints

- use std::path::{Path, PathBuf};
- Inside, call fs::read_to_string(path.as_ref()) and use ? on it.
- .lines().count() counts a last line with no newline too.

## Explanation

AsRef<Path> is implemented for str, String, Path, PathBuf, OsStr and more, so one signature accepts them all without forcing the caller to convert.
