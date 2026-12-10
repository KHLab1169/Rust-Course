# A tiny command parser

Parse commands from words with slice patterns, ["add", item], ["remove", item], ["list"] and ["rename", old, new], returning an enum Command or an Err with a helpful message.

## Hints

- let words: Vec<&str> = line.split_whitespace().collect(); match words.as_slice() { ... }
- ["add", item] => Ok(Command::Add(item.to_string()))
- [] => Err("empty command".into()), and [other, ..] => Err(format!("unknown command {other}")).

## Explanation

Each arm documents one command's exact shape, so the parser reads like its own specification. The cmd @ (... | ...) arm gives a better error than "unknown" when the command exists but the arguments are wrong.

## Checklist

- Parse commands from words with slice patterns, ["add", item], ["remove", item], ["list"] and ["rename", old, new], returning an enum Command or an Err with a helpful message
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
