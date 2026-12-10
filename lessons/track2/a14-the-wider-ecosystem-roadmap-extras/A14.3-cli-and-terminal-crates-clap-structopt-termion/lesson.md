# CLI and terminal crates: clap, structopt, termion

Build polished command-line tools: clap's derive API (which absorbed structopt, now in maintenance), coloured output that switches off when piped, terminal control with termion (Unix only) or crossterm (cross-platform), and full terminal UIs with ratatui.

## Idea

Good command-line tools feel consistent: helpful `--help`, clear errors, sensible exit codes, and output that works both for people and for scripts. **clap** is the standard argument parser. Its **derive API** builds the parser from a struct, with doc comments as help text; this idea came from **structopt**, which is now in maintenance mode and points to clap.

Colour helps people and hurts scripts, so the convention is to colour only when standard output is a terminal (`std::io::IsTerminal`) and to offer `--color auto|always|never`. For moving the cursor, raw keyboard input or clearing the screen, **termion** is a small Unix-only crate and **crossterm** works on Windows too. **ratatui** builds full terminal user interfaces (panels, lists, charts) on top of crossterm.

Test a CLI from the outside too: **assert_cmd** runs the compiled binary with arguments and checks its output and exit code, which catches mistakes unit tests can't see.

## How

- `#[derive(Parser)]` with `#[arg(short, long)]`, `ValueEnum` for fixed choices, `Args::parse()`.
- Colour only when `stdout().is_terminal()`, overridable with a flag.
- Exit codes: 0 success, 1 failure, 2 usage error (a common convention).
- Terminal control: crossterm (cross-platform) or termion (Unix); TUIs: ratatui.
- End-to-end tests: `assert_cmd::Command::cargo_bin("name")`.

## Common mistakes

**Always printing colour codes.** They corrupt logs and break text comparisons in tests.

**Exiting with 0 on failure.** Scripts and CI rely on the exit code.

**Writing errors to stdout.** Use stderr so piped output stays clean.

**Starting new code with structopt.** Use clap's derive API.

## Key points

- clap derive is the standard; structopt led to it.
- Colour only for terminals, with a --color override.
- crossterm for cross-platform terminal control; ratatui for TUIs.
- Test the binary end to end with assert_cmd.
