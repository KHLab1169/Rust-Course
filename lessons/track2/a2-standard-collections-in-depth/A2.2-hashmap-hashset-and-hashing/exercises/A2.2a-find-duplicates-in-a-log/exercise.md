# Find duplicates in a log

Given a list of request ids, return the ids that appear more than once, sorted, using one HashSet for the ids seen and another for the duplicates.

Specification:
- fn duplicates(ids: &[&str]) -> Vec<String> returns each id that appears more than once, once, sorted.
- Ids are compared exactly: "R1" and "r1" are different ids.

Examples:
- duplicates(&["r1", "r2", "r1", "r3", "r2", "r1"]) is vec!["r1", "r2"].

Edge cases: an id that appears three times is still listed once. With no repeats, or no ids, the result is empty.

## Hints

- seen.insert(id) returns false if the id was already there.
- Add those ids to a dups set so each is reported once.
- Collect, sort and return as a Vec.

## Explanation

Duplicate request ids in logs often reveal retries or double submissions, a classic QA finding. Two sets keep the logic linear time.
