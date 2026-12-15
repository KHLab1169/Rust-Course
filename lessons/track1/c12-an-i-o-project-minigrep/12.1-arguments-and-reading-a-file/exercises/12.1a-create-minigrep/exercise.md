# Create minigrep

Create the minigrep project, save a poem.txt with a few lines next to Cargo.toml, and get the first version running with cargo run -- frog poem.txt.

## Hints

- cargo new minigrep, then put poem.txt in the project folder, not in src.
- Collect the arguments with let args: Vec<String> = env::args().collect();
- Paths are relative to the folder you run cargo from.

## Explanation

env::args panics if an argument is not valid Unicode; env::args_os exists for that rare case. For a learning project args is fine.

## Checklist

- Create the minigrep project, save a poem.txt with a few lines next to Cargo.toml, and get the first version running with cargo run -- frog poem.txt
- The program prints frog and poem.txt, or the poem's text, with no panic
- cargo build shows no warnings
