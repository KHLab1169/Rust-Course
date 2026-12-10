# Exit codes and stderr

Make a CLI that validates an email list file and exits with code 0 if all are valid, 1 if some are invalid (printing them to stderr), and 2 for usage or I/O errors. Explain why distinct exit codes matter in scripts and CI.

## Hints

- std::process::ExitCode lets main return a code cleanly.
- Use eprintln! for invalid entries and errors.
- Keep the validation in a separate function you can test.

## Explanation

Scripts and CI pipelines decide what to do next from the exit code, so "some data was invalid" (1) and "the tool could not run" (2) should be distinguishable, the same convention grep and many Unix tools use.

## Checklist

- Make a CLI that validates an email list file and exits with code 0 if all are valid, 1 if some are invalid (printing them to stderr), and 2 for usage or I/O errors
- Explain why distinct exit codes matter in scripts and CI
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
