# Practice: Run returns errors instead of exiting

Write run(config) that reads the file and returns the matching lines, giving back an error instead of exiting.

Specification:
- Config has query: String and file_path: String.
- Read the file with fs::read_to_string(&config.file_path).
- On success return Ok(lines) with every line that contains the query, as owned Strings.
- If reading fails with error E, return Err("could not read FILE: E").

Examples:
- for a file holding "a cat\na dog", query "cat" gives Ok(vec!["a cat"])

Edge cases: no matching lines is Ok(vec![]), not an error.

## Hints

- fs::read_to_string(&config.file_path) gives a Result: match on it.
- On Err(e), return Err(format!("could not read {}: {e}", config.file_path)) instead of exiting.
- Loop over contents.lines() and push each matching line as an owned String with line.to_string().

## Explanation

Returning the error lets main decide what to do (print it and exit with a status code), and lets tests check the failure without the process ending. Owned Strings in the result mean the lines outlive the file contents read inside run.
