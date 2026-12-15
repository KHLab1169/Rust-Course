# A missing file

Make run's error name the file it couldn't read, instead of passing on the bare "No such file or directory".

Specification:
- pub struct Config { query, file_path } is given, as in the refactored minigrep.
- run(config: Config) -> Result<(), Box<dyn Error>> reads the file and prints the lines containing the query.
- When the file can't be read, run returns an Err whose message includes the file path, such as "cannot read poem.txt: No such file or directory (os error 2)".

Examples:
- run with file_path "no_such_file.txt" returns an Err whose text contains "no_such_file.txt"
- run with a file that exists returns Ok(())

Edge cases: the original error's text should still be in the message, after the file name.

## Hints

- Instead of fs::read_to_string(&config.file_path)?, match on the result.
- In the Err(e) arm, return Err(Box::from(format!("cannot read {}: {e}", config.file_path))).
- Box::from turns a String into a Box<dyn Error>.

## Explanation

? passes errors on as they are, and an io::Error doesn't know which file it was about. Adding the path where you still have it makes the message useful: "cannot read poem.txt: No such file or directory" tells the user what to fix.
