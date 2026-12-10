# Arguments and reading a file

Read command-line arguments with std::env::args, collect them into a Vec, and read a whole file with fs::read_to_string.

## Idea

The chapter's project is **minigrep**, a small version of the classic `grep` tool: `minigrep QUERY FILE` prints every line of the file that contains the query. It brings together much of the first half of the book: command-line arguments, files, strings, error handling, modules and tests.

Arguments come from **`std::env::args()`**, an iterator over the program's arguments as `String`s; the first is the program's own path. `let args: Vec<String> = env::args().collect();` gathers them; `collect` needs the type annotation to know what collection to build. (`env::args` panics if an argument is not valid Unicode; `env::args_os` returns `OsString`s for programs that must handle any file name.)

Reading the whole file is one call: **`fs::read_to_string(path)`** returns `Result<String, io::Error>`. The first version keeps everything in `main`, uses indexing for the arguments and `expect` for the file, and simply prints what it read. It works for the happy path, and it is deliberately naive: missing arguments panic with an index-out-of-bounds message and errors are reported crudely. The next lessons fix that step by step, which is how real programs grow.

## How

- `let args: Vec<String> = env::args().collect();` (args[0] is the program).
- Run with `cargo run -- the poem.txt`; arguments after `--` go to the program.
- `fs::read_to_string(path)` returns `Result<String, io::Error>`.
- First version: indexing and `expect` (to be improved).
- `env::args_os` when file names may not be valid Unicode.

## Common mistakes

**Forgetting that `args[0]` is the program name.** The first user argument is at index 1.

**Indexing arguments directly in real programs.** Missing arguments panic. Validate and report usage.

**`expect` messages that blame the user vaguely.** Error messages should say what to do.

## Key points

- `env::args().collect::<Vec<String>>()` gathers command-line arguments.
- `fs::read_to_string` reads a whole file into a String, returning a Result.
- The first version keeps everything in main, on purpose.
- Its weaknesses (panics, poor messages) motivate the refactoring.
