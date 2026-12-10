# Recap: Ecosystem I: data, CLIs and HTTP

## Summary

- serde derives turn structs and enums into JSON, TOML and many other formats, with rename, default, optional and tagged forms.
- clap's derive API builds arguments, options, subcommands, validation and help from types and doc comments.
- Make CLIs testable with try_parse_from, and report outcomes with stderr and exit codes.
- reqwest makes HTTP calls with JSON decoding, timeouts and headers; reuse one Client and call error_for_status.
- buffer_unordered limits concurrent requests in a stream.

## Functions

| Call | What it does |
| --- | --- |
| #[derive(Serialize, Deserialize)] | Make a type serialisable. |
| serde_json::from_str / to_string | JSON in and out. |
| toml::from_str | Parse TOML configuration. |
| #[derive(Parser)] / Cli::parse() | Define and parse a CLI with clap. |
| Cli::try_parse_from([...]) | Parse arguments in tests. |
| std::process::ExitCode | Return an exit status from main. |
| client.get(url).send().await?.error_for_status()?.json().await? | The usual reqwest chain. |
| stream::iter(xs).map(f).buffer_unordered(n) | Bounded concurrent futures. |

## Next

A12 covers web servers, databases, unsafe code with FFI, and WebAssembly.
