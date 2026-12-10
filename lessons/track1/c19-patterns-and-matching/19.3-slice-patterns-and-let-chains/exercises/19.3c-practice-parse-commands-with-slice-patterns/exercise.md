# Practice: Parse commands with slice patterns

Write parse_command(line) that turns words into a Command using slice patterns.

Specification:
- enum Command { Add { name: String, qty: u32 }, Remove(String), List, Help } derives Debug and PartialEq.
- Accepted forms (words split on whitespace): add NAME QTY, add NAME (qty 1), remove NAME, list, help or an empty line.
- QTY must be a positive whole number, otherwise Err("bad quantity: TEXT").
- Anything else gives Err("unknown command: LINE") with the trimmed line.

Examples:
- parse_command("add tea 3") is Ok(Add { name: "tea", qty: 3 })
- parse_command("   ") is Ok(Help)

Edge cases: "remove" with no name is unknown; "add tea 0" is a bad quantity.

## Hints

- Collect the words into a Vec<&str> and match on words[..].
- Patterns like ["add", name, qty] check the length and the first word at once.
- [] | ["help"] matches either an empty line or help.

## Explanation

Slice patterns make the accepted grammar readable at a glance: each arm is one form of the command. Anything that doesn't fit falls through to a single error arm, so no malformed input slips through.
