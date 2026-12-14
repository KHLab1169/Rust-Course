# Sum numbers from a file

Write sum_file(path) that reads one whole number per line from a file and returns the total, passing any problem back to the caller with ?.

Specification:
- path is a &str; return a Result<i64, Box<dyn Error>>.
- Blank lines are skipped, and spaces around a number are ignored.
- A file that can't be read, or a line that isn't a whole number, is an Err.
- main is written for you: it writes a small file, prints its total and removes it.

Examples:
- A file containing "10\n20\n\n12\n" gives Ok(42)

Edge cases: a line " 5 " counts as 5; a line "abc" makes the whole result an Err; an empty file gives Ok(0).

## Hints

- fs::read_to_string(path)? reads the whole file, or returns the error.
- Loop over contents.lines(), trim each line, and continue when it's empty.
- line.parse::<i64>()? turns the text into a number, or returns the error; Box<dyn Error> accepts both kinds of error.

## Explanation

? keeps the function short: each step that can fail either gives its value or returns the error at once. Box<dyn Error> lets one function return both an I/O error and a parse error. Skipping lines that don't parse would hide a broken file, so a bad line is an error.
