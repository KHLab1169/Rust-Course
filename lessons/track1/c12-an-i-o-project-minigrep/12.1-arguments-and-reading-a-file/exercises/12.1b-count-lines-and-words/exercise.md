# Count lines and words

Extend the first version of minigrep so it prints how many lines and words the file has, before printing the text. The counting goes in counts(contents), which main prints.

Specification:
- counts(contents: &str) -> String returns "N lines, M words" for the text.
- Words are separated by any whitespace.
- main is written for you: it reads the file named on the command line and prints counts, then the text.

Examples:
- counts("I'm nobody! Who are you?\nAre you nobody, too?\n") returns "2 lines, 9 words"

Edge cases: an empty file gives "0 lines, 0 words", and a blank line counts as a line.

## Hints

- contents.lines().count() counts lines; a final newline doesn't add an empty line.
- contents.split_whitespace().count() counts words.
- format!("{} lines, {} words", lines, words) builds the text.

## Explanation

Putting the counting in its own function, rather than in main, means it can be tested without a file or command-line arguments. That's the idea chapter 12 builds on: main gathers the input, and functions do the work.
