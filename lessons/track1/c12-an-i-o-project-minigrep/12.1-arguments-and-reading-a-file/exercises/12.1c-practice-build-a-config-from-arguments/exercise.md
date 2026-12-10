# Practice: Build a Config from arguments

Write Config::build(args) for a minigrep-style tool.

Specification:
- Config has public fields query: String, file_path: String and ignore_case: bool, and derives Debug and PartialEq.
- args is a slice of Strings in the same shape as std::env::args(): the program name comes first.
- Return Err("not enough arguments") if the query or the file path is missing.
- An optional third argument "-i" sets ignore_case; any other third argument returns Err("unknown option: TEXT").

Examples:
- ["minigrep", "to", "poem.txt"] gives query "to", file_path "poem.txt", ignore_case false
- adding "-i" sets ignore_case to true

Edge cases: ["minigrep"] and ["minigrep", "to"] are both errors.

## Hints

- args[0] is the program name, so the query is args[1].
- args.get(3) is None when there is no option, and Some(option) when there is.
- Inside Some(option), compare with if option == "-i"; anything else is an error.

## Explanation

Taking a slice instead of calling std::env::args() inside build is what makes it testable. Rejecting unknown options instead of ignoring them saves a user from wondering why -I did nothing.
