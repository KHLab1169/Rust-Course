# A flag beats the variable

Let a --ignore-case or -i argument anywhere on the command line turn on case-insensitive search, as well as the environment variable.

Specification:
- pub struct Config { query, file_path, ignore_case } is given.
- Config::build(args: &[String], env_ignore: bool) -> Result<Config, &'static str>. args[0] is the program name. Any other argument that is -i or --ignore-case turns ignore_case on; other arguments starting with - are skipped; the first two remaining arguments are the query and the file path.
- ignore_case is true when the flag is there or env_ignore is true.
- With fewer than two remaining arguments, return Err("usage: minigrep [-i] QUERY FILE").
- Add your own tests for build, checking both the flag and its absence; they aren't graded.

Examples:
- ["mg", "-i", "to", "poem.txt"] gives query "to", file_path "poem.txt", ignore_case true
- ["mg", "to", "poem.txt", "--ignore-case"] also turns it on
- ["mg", "to", "poem.txt"] with env_ignore false gives ignore_case false; with env_ignore true, true

Edge cases: ["mg", "-i", "to"] is an Err: the flag doesn't count as the query.

## Hints

- Loop over &args[1..]: a flag sets a bool, and anything not starting with - goes into a Vec of positional arguments.
- Check the Vec's length before taking positional[0] and positional[1].
- Taking env_ignore as a parameter keeps build easy to test: the caller passes env::var("IGNORE_CASE").is_ok().

## Explanation

Passing the environment value in, instead of reading it inside build, makes build a pure function of its arguments, so tests can check every combination without touching the real environment. Collecting positional arguments separately is what lets the flag go anywhere.
