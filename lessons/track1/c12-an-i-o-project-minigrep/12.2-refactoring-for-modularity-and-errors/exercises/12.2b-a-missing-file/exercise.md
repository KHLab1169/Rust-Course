# A missing file

Run your refactored minigrep with a file that does not exist and confirm the error comes from run through the ? operator. Change the message so it names the missing file.

## Hints

- The io::Error message is "No such file or directory (os error 2)" or similar.
- Match on fs::read_to_string(&config.file_path); in the Err(e) arm, return your own message that names the file.
- Box::from(a String) turns your message into the Box<dyn Error> that run returns.

## Explanation

Matching on the error lets you add context such as the file name before returning it. Lesson 13.1 shows the shorter map_err(|e| ...) form, and Track 2 introduces the anyhow crate, which does this with .context("...").

## Checklist

- Run your refactored minigrep with a file that does not exist and confirm the error comes from run through the ? operator
- Change the message so it names the missing file
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
