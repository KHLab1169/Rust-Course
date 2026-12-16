# Context everywhere

Write an app function that reads a list of file paths from a manifest file and returns their total size in bytes, adding context to every fallible step so a failure names the exact file.

The checks here can't load the anyhow crate, so the starter has a small stand-in with the same names. Your function is written exactly as it would be with the real crate. Then move it to your own project, delete the stand-in and add anyhow.

Specification:
- fn total_size(manifest: &str) -> Result<u64> reads the file at the path manifest, which lists one file path per line, and returns the sizes of those files added together.
- If the manifest can't be read, the error's context names the manifest. If a listed file can't be checked, the context names that file.
- Blank lines, and spaces around a path, are ignored.

Examples:
- With a manifest listing two files of 5 and 7 bytes, total_size returns Ok(12).

Edge cases: an empty manifest gives 0. A missing file after several good ones is still an error.

## Hints

- fs::metadata(path).with_context(|| format!("checking {path}"))?.len()
- Skip blank lines in the manifest.
- In a test, list a missing file and check the error text contains its name.

## Explanation

with_context takes a closure, so the format! only runs when there is an error. A good error message answers "what were you trying to do" and "what went wrong"; context supplies the first part.

## Checklist

- total_size runs in your own project with the real anyhow crate, without the stand-in
- A test with a missing file finds that file's name in the error
- Blank lines in the manifest are skipped
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
