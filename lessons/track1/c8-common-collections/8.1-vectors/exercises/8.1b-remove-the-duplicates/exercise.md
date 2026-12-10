# Remove the duplicates

Write dedup_keep_order(v: &[i32]) -> Vec<i32> that removes repeated values but keeps the first time each value appears.

## Hints

- Keep a HashSet of values you have already seen.
- seen.insert(x) returns true when x was not there before.
- Push x into the result only when insert returned true.

## Explanation

Vec has its own dedup method, but it only removes repeats that sit next to each other. The HashSet approach handles repeats anywhere and still runs in a single pass.

## Checklist

- Write dedup_keep_order(v: &[i32]) -> Vec<i32> that removes repeated values but keeps the first time each value appears
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
