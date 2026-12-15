# Load a config file

Define a Config with server (host, port), a list of upstream URLs and an optional log_level defaulting to "info", load it from TOML, and test both a full file and a minimal one.

## Hints

- Nested tables in TOML map to nested structs.
- #[serde(default = "default_level")] calls a function for the default.
- toml::from_str returns a Result with a helpful message on errors.

## Explanation

The port check comes for free because u16 cannot hold 99999, and serde reports exactly which key failed. Typed configuration catches mistakes at start-up instead of deep inside the program.

## Checklist

- Define a Config with server (host, port), a list of upstream URLs and an optional log_level defaulting to "info", load it from TOML, and test both a full file and a minimal one
- The minimal file gets log_level "info"
- A port of 99999 gives an error, not a wrong number
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
