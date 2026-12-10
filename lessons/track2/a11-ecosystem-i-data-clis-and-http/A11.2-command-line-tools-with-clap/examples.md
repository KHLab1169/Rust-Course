# Examples for A11.2

## Worked example: A todo CLI skeleton

Doc comments become help text, types become validation (Done needs a number, priority must be low, normal or high), and errors and --help come for free. env = "TODO_FILE" lets the environment supply a default.

## Example 1: A todo CLI skeleton, parsed from several command lines

The struct is the whole interface: the typed fields parsed words into a `Vec<String>`, a value enum and a validated id. Invalid input got clap's standard messages, including the allowed values for `--priority`, a range error for `0` and a "similar subcommand" suggestion for the typo. The usage line and the "For more information, try --help" hint that clap adds are filtered out here to keep the output short.

## Example 2: The generated help text

Doc comments became the description and each option's help line, and default values were added automatically. This is what users see with `--help`, generated from the same struct that does the parsing, so documentation and behaviour can't drift apart.
