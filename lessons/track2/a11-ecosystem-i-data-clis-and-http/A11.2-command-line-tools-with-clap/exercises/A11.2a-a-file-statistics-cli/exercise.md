# A file statistics CLI

Build a clap CLI fstat with a list of file paths, a --format option accepting text or json, and a --top N option showing the N longest lines. Test the argument parsing with Cli::try_parse_from.

Write the function that does the counting here first. Then build the command line around it in your own project.

Specification:
- struct Stats, with lines and longest, is written for you.
- fn stats(text: &str, top: usize) -> Stats returns the number of lines, and the top longest lines, longest first. Length is counted in characters, and lines of the same length stay in the order of the file.

Examples:
- stats("bb\na\ncccc\n", 2) has 3 lines, and the longest are "cccc" and "bb".

Edge cases: with top 0 there are no longest lines. When top is larger than the number of lines, all of them are listed. An empty text has 0 lines.

## Hints

- sort_by_key with std::cmp::Reverse puts the longest first, and keeps lines of the same length in order.
- In your project, #[arg(required = true)] paths: Vec<PathBuf> collects one or more paths, and a ValueEnum enum gives the allowed formats.
- Let serde_json write the JSON, with the longest lines in it too.
- try_parse_from(["fstat", "a.txt", "--top", "3"]) lets tests parse without a real command line.

## Explanation

try_parse_from makes the command-line interface itself testable, a step many tools skip. The JSON comes from serde_json, which escapes quotes and backslashes for you; hand-built strings break on the first line that contains one.

## Checklist

- Build a clap CLI fstat with a list of file paths, a --format option accepting text or json, and a --top N option showing the N longest lines
- Running it with no paths, or with an unknown format, gives clap's usage error
- --top 3 prints the three longest lines, and leaving it out prints none
- A missing file gives an error naming it, and the exit code isn't 0
- Test the argument parsing with Cli::try_parse_from
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
