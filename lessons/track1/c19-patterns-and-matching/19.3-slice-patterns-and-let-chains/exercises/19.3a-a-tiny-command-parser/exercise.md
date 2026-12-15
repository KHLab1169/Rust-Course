# A tiny command parser

Write parse, which turns a line of words into a Command with slice patterns, or an Err with a helpful message.

Specification:
- enum Command { Add(String), Remove(String), List, Rename(String, String) } is written for you.
- fn parse(line: &str) -> Result<Command, String> splits line into words on whitespace and matches the slice:
- ["add", item], ["remove", item], ["list"] and ["rename", old, new] give the matching Command.
- No words at all gives Err("empty command").
- A known command with the wrong number of words gives Err("wrong number of arguments for <command>").
- Anything else gives Err("unknown command <first word>").

Examples:
- parse("add milk") is Ok(Command::Add("milk".into())) and parse("rename milk oat-milk") is Ok(Command::Rename("milk".into(), "oat-milk".into())).
- parse("add") is Err("wrong number of arguments for add") and parse("fly away") is Err("unknown command fly").

Edge cases: extra spaces don't matter: "  add   milk " is still Add("milk").

## Hints

- let words: Vec<&str> = line.split_whitespace().collect(); then match words.as_slice() { ... }
- ["add", item] => Ok(Command::Add(item.to_string()))
- cmd @ ("add" | "remove" | "rename" | "list") binds the command name in one arm, after the exact shapes.

## Explanation

Each arm documents one command's exact shape, so the parser reads like its own specification. The cmd @ (... | ...) arm gives a better error than "unknown" when the command exists but the arguments are wrong.
