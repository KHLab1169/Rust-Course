# A file statistics CLI

Build a clap CLI fstat with a list of file paths, a --format option accepting text or json, and a --top N option showing the N longest lines. Test the argument parsing with Cli::try_parse_from.

## Hints

- #[arg(required = true)] paths: Vec<PathBuf> collects one or more paths.
- A ValueEnum enum gives the allowed formats.
- try_parse_from(["fstat", "a.txt", "--top", "3"]) lets tests parse without a real command line.

## Explanation

try_parse_from makes the command-line interface itself testable, a step many tools skip. In real JSON output use serde_json rather than hand-building strings.

## Checklist

- Build a clap CLI fstat with a list of file paths, a --format option accepting text or json, and a --top N option showing the N longest lines
- Test the argument parsing with Cli::try_parse_from
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
