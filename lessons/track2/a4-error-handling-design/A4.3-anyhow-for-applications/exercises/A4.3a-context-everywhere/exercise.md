# Context everywhere

Write an app function that reads a list of file paths from a manifest file and returns their total size in bytes, adding context to every fallible step so a failure names the exact file.

## Hints

- fs::metadata(path).with_context(|| format!("checking {path}"))?.len()
- Skip blank lines in the manifest.
- In a test, list a missing file and check the error text contains its name.

## Explanation

with_context takes a closure, so the format! only runs when there is an error. A good error message answers "what were you trying to do" and "what went wrong"; context supplies the first part.

## Checklist

- Write an app function that reads a list of file paths from a manifest file and returns their total size in bytes, adding context to every fallible step so a failure names the exact file
- A test with a missing file finds that file's name in the error
- Blank lines in the manifest are skipped
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
