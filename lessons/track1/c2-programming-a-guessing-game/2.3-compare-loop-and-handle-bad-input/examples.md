# Examples for 2.3

## Worked example: The finished guessing game

parse can fail, so it returns a Result; matching on Ok and Err lets you decide what to do instead of crashing. The type annotation u32 tells parse what kind of number to produce. match must cover every case, so you can never forget the Equal branch.

## Example 1: The finished game, with scripted guesses

Each pass of the loop reads one line and parses it; "twenty" fails, gets a friendly message and `continue` moves on without counting a try. `cmp` returns an Ordering and `match` handles all three outcomes; the winning arm `break`s out, so the final 99 is never read. A fixed secret makes the run repeatable here.

## Example 2: match must cover every case

The compiler refuses the program because `Ordering::Equal` is not handled, and it names the missing pattern. This exhaustiveness check is why a `match` in Rust can be trusted: adding a new variant to an enum later makes the compiler point at every match that must deal with it.
