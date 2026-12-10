# AsRef for flexible inputs

Write fn count_lines<P: AsRef<Path>>(path: P) -> std::io::Result<usize> and show it accepting a &str, a String and a PathBuf.

## Hints

- use std::path::{Path, PathBuf};
- Inside, call fs::read_to_string(path.as_ref()).
- std's own fs functions are written exactly like this.

## Explanation

AsRef<Path> is implemented for str, String, Path, PathBuf, OsStr and more, so one signature accepts them all without forcing the caller to convert.

## Checklist

- Write fn count_lines<P: AsRef<Path>>(path: P) -> std::io::Result<usize> and show it accepting a &str, a String and a PathBuf
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
