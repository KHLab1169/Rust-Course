# Sum numbers from a file

Write sum_file(path: &str) -> Result<i64, Box<dyn Error>> that reads one integer per line and returns the total. Blank lines are skipped; a bad line is an error.

## Hints

- Read the whole file with fs::read_to_string(path)?.
- Loop over contents.lines(), skip lines where trim() is empty.
- line.trim().parse::<i64>()? turns a parse error into the Box<dyn Error> automatically.

## Explanation

Two different error types (io::Error and ParseIntError) flow through the same ? because both convert into Box<dyn Error>. Track 2's module A4 shows how to make your own error enum when callers need to tell them apart.

## Checklist

- Write sum_file(path: &str) -> Result<i64, Box<dyn Error>> that reads one integer per line and returns the total
- Blank lines are skipped; a bad line is an error
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
