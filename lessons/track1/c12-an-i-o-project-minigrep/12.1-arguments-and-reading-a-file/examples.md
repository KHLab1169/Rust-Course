# Examples for 12.1

## Worked example: The first version of minigrep

Arguments after -- go to your program instead of to cargo. Indexing args panics if the user gives too few arguments, which this first version does not handle yet; the next lesson fixes that properly.

## Example 1: The first version of minigrep

The argument vector is built by hand here so the example runs without a terminal; in the real program it is `env::args().collect()`, with the same shape: the program name first, then the query and the file. The file is read in one call and each matching line is printed. Missing arguments would still panic with an unhelpful message.

## Example 2: What the naive version does with too few arguments

Indexing past the end of the argument list panics with "index out of bounds: the len is 2 but the index is 2", which tells a user nothing about how to run the program. The next lesson replaces indexing with a `Config::build` function that returns a clear error instead.
