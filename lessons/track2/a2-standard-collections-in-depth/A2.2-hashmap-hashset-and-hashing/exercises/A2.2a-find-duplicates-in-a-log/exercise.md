# Find duplicates in a log

Given a list of request ids, return the ids that appear more than once, sorted, using a HashSet for seen ids and another for duplicates.

## Hints

- seen.insert(id) returns false if the id was already there.
- Add those ids to a dups set so each is reported once.
- Collect, sort and return as a Vec.

## Explanation

Duplicate request ids in logs often reveal retries or double submissions, a classic QA finding. Two sets keep the logic linear time.

## Checklist

- Given a list of request ids, return the ids that appear more than once, sorted, using a HashSet for seen ids and another for duplicates
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
