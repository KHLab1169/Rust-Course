# Wire up ignore_case

Fill in the case-insensitive version of minigrep: build reads IGNORE_CASE from the environment, matching_lines picks the right search, and main reports errors on standard error.

Specification:
- Config has an ignore_case field. Config::build(args) returns Err("not enough arguments") with fewer than three arguments; otherwise query and file_path come from args[1] and args[2], and ignore_case is true when the IGNORE_CASE variable is set at all.
- search is written for you. search_case_insensitive(query, contents) returns the lines that contain query, ignoring case.
- matching_lines(config, contents) uses search_case_insensitive when config.ignore_case is true, and search otherwise; run, written for you, prints its result.
- In main, change both error messages from println! to eprintln!.

Examples:
- With IGNORE_CASE unset, Config::build for ["minigrep", "to", "poem.txt"] gives ignore_case false; set, true.
- search_case_insensitive("rUsT", "Rust:\nTrust me.") returns vec!["Rust:", "Trust me."]

Edge cases: with ignore_case false, matching_lines for "rUsT" finds nothing in that text.

## Hints

- env::var("IGNORE_CASE").is_ok() is true when the variable is set, to anything.
- In search_case_insensitive, lowercase the query once, and each line as you check it.
- matching_lines is one if: if config.ignore_case { ... } else { ... }.

## Explanation

Error messages on standard error stay on the screen when the output is redirected to a file: cargo run -- to poem.txt > output.txt saves only the matches. Keeping the choice of search in matching_lines, not in run, means it can be tested without reading a file.
