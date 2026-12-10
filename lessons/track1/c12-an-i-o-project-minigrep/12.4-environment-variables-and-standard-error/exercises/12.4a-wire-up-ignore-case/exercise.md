# Wire up IGNORE_CASE

Add an ignore_case bool to Config, fill it from the environment in build, and choose between search and search_case_insensitive in run. Switch every error message in main to eprintln!.

## Hints

- In build, add ignore_case env::var("IGNORE_CASE").is_ok() to the struct literal.
- In run: let results = if config.ignore_case { search_case_insensitive(...) } else { search(...) };
- Test with cargo run -- to poem.txt > output.txt and make sure errors still appear on screen.

## Explanation

Reading the environment in build keeps run pure and testable; tests can construct a Config with ignore_case set either way without touching real environment variables, which would be shared between parallel tests.

## Checklist

- Add an ignore_case bool to Config, fill it from the environment in build, and choose between search and search_case_insensitive in run
- Switch every error message in main to eprintln!
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
