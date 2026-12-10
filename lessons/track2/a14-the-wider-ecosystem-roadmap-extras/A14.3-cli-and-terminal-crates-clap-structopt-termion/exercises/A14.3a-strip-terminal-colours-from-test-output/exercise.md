# Strip terminal colours from test output

CLI tools built with termion, crossterm or clap colour their output with ANSI escape codes, which break log parsers and snapshot tests. Write strip_ansi(text) and visible_width(text).

Specification:
- An escape sequence starts with the ESC character ('\x1b') followed by '['; it continues with digits and ';' and ends with one letter (such as m for colours or K for clear line). Remove whole sequences.
- Any other character, including a lone ESC not followed by '[', is kept.
- visible_width returns the number of characters left after stripping.

Examples:
- strip_ansi("\x1b[32mok\x1b[0m") returns "ok"
- strip_ansi("\x1b[1;31mFAILED\x1b[0m test") returns "FAILED test"
- visible_width("\x1b[33mwarn\x1b[0m") is 4

Edge cases: text without escapes is unchanged; accented characters count as one each.

## Hints

- Walk the characters with a peekable iterator so you can check the one after ESC.
- Inside a sequence, skip characters until the first ASCII letter, and skip that too.
- Count characters with chars().count(), not bytes.

## Explanation

Stripping colour codes is a standard step before comparing CLI output in tests, or before writing it to a log file. Tools like clap and termcolor turn colour off when output isn't a terminal, but a test that captures a pseudo-terminal still sees the codes.
