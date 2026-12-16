# Give minigrep a proper CLI

Replace minigrep's hand-written argument parsing with clap derive: positional query and paths, --ignore-case, and --color with the values auto, always and never. Colour matches only when stdout is a terminal (std::io::IsTerminal) unless --color says otherwise, and add a test that runs the binary with assert_cmd and checks the output has no escape codes when piped.

Write the two functions behind --color here first. Then use them in your own minigrep.

Specification:
- enum Color is written for you.
- fn use_color(choice: Color, is_terminal: bool) -> bool is true for Always, false for Never, and follows is_terminal for Auto.
- fn highlight(line: &str, query: &str, color: bool) -> String puts an escape code for a colour, such as \x1b[31m, before every match of query in line, and the reset code \x1b[0m after it. Without color, or when nothing matches, the line comes back as it is. Upper and lower case count as different here.

Examples:
- highlight("to be or not to be", "to", true) colours two matches.

Edge cases: an empty query colours nothing. Apart from the escape codes, the text never changes.

## Hints

- match on the choice; only Auto looks at is_terminal.
- line.replace(query, ...) puts the codes around every match at once.
- In your project, std::io::stdout().is_terminal() tells you whether output goes to a terminal.
- assert_cmd::Command::cargo_bin("minigrep") runs your binary in a test.
- Your strip_ansi from the previous exercise makes a good assertion helper.

## Explanation

Turning colour off when output isn't a terminal is the convention users and CI logs expect, and testing the binary end to end with assert_cmd catches mistakes unit tests can't: wrong exit codes, help text, argument errors.

## Checklist

- In your project, arguments are declared with clap derive and --help reads well
- Colour follows --color, and auto checks for a terminal
- An assert_cmd test checks piped output has no escape codes
