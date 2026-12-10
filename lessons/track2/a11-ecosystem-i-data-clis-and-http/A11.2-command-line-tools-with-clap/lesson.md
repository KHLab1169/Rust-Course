# Command-line tools with clap

Define arguments, options, flags and subcommands with clap's derive API, generate help and version output, validate values, and read configuration from environment variables.

## Idea

**clap** is the standard crate for command-line parsing. With its **derive API**, you describe the interface as a struct: each field becomes an argument, its type decides parsing and validation (`u16`, `PathBuf`, `bool` flags, `Option<T>` optional, `Vec<T>` repeated), doc comments become help text, and `#[derive(Parser)]` generates `Cli::parse()`, which reads `std::env::args`, prints errors and help, and exits with the right code.

Attributes control the details: `#[arg(short, long)]` for `-v`/`--verbose`, `default_value_t`, `value_enum` for a fixed set of choices, `value_parser = clap::value_parser!(u8).range(1..=10)` for ranges, `env = "TODO_FILE"` to fall back to an environment variable (with the `env` feature), and `#[command(version, about)]` for `--version` and the description. **Subcommands** (`git commit`, `cargo build`) are an enum deriving `Subcommand`, each variant with its own arguments.

clap gives users consistent behaviour for free: `--help` and `-h`, suggestions for typos ("did you mean"), clear errors for missing or invalid values, and exit code 2 for usage errors. For tests, **`Cli::try_parse_from([...])`** parses a given list instead of the real arguments and returns errors instead of exiting.

## How

- `#[derive(Parser)] #[command(version, about)] struct Cli { ... }`; `Cli::parse()`.
- Fields: `#[arg(short, long)]`, `default_value_t`, `Option<T>`, `Vec<T>`, `bool` flags.
- Subcommands: `#[command(subcommand)] cmd: Command` with `#[derive(Subcommand)] enum Command`.
- Validation: types, `value_enum`, `value_parser!(...).range(..)`; `env = "VAR"` with the env feature.
- Test with `Cli::try_parse_from(["prog", "add", "milk"])`.

## Common mistakes

**Parsing `std::env::args()` by hand.** You lose help, validation and conventional errors.

**Stringly typed options.** Use numeric types, `PathBuf` and value enums so clap validates them.

**Calling `parse()` in tests.** Use `try_parse_from` with explicit arguments.

## Key points

- A derived struct is both the parser and the documentation.
- Types and attributes provide validation, defaults and env fallbacks.
- Subcommands are enums of argument structs.
- `try_parse_from` makes the CLI testable.
