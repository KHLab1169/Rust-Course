# A second binary

Add src/bin/stats.rs to the tally package that prints the sum of 1 to 100 using tally::add in a loop. Run it with cargo run --bin stats.

## Hints

- Every file in src/bin becomes its own binary named after the file.
- It needs its own fn main.
- cargo run alone now asks you to pick a binary, so pass --bin.

## Explanation

Extra binaries are handy for small tools that share one library, such as an admin command next to a server. Set default-run in Cargo.toml if you want cargo run to pick one without --bin.

## Checklist

- Add src/bin/stats.rs to the tally package that prints the sum of 1 to 100 using tally::add in a loop
- Run it with cargo run --bin stats
- You could explain each point out loud to someone else
