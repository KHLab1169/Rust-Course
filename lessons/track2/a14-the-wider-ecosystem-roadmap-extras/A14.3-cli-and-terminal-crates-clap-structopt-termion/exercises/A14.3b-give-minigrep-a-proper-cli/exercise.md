# Give minigrep a proper CLI

Replace minigrep's hand-written argument parsing with clap derive: positional query and paths, --ignore-case, and --color with the values auto, always and never. Colour matches only when stdout is a terminal (std::io::IsTerminal) unless --color says otherwise, and add a test that runs the binary with assert_cmd and checks the output has no escape codes when piped.

## Hints

- std::io::stdout().is_terminal() tells you whether output goes to a terminal.
- assert_cmd::Command::cargo_bin("minigrep") runs your binary in a test.
- Your strip_ansi from the previous exercise makes a good assertion helper.

## Explanation

Turning colour off when output isn't a terminal is the convention users and CI logs expect, and testing the binary end to end with assert_cmd catches mistakes unit tests can't: wrong exit codes, help text, argument errors.

## Checklist

- Arguments are declared with clap derive and --help reads well
- Colour follows --color, and auto checks for a terminal
- An assert_cmd test checks piped output has no escape codes
