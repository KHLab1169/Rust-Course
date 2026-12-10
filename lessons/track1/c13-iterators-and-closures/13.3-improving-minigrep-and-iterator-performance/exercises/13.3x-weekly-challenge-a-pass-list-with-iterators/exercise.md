# Weekly challenge: A pass list with iterators

This challenge mixes chapter 13: closures and iterator adaptors (filter, map, collect) and sorting with a key closure.

Write pass_list(scores, pass_mark) that takes a slice of (name, score) pairs and returns the lines for everyone at or above pass_mark.

Specification:
- Each line is "NAME: SCORE".
- Sort from highest score to lowest; equal scores keep their original order (Rust's sort is stable).

Examples:
- pass_list(&[("ana", 72), ("bo", 40), ("cy", 91)], 50) returns ["cy: 91", "ana: 72"]

Edge cases: nobody passing returns an empty Vec.

## Hints

- scores.iter().filter(|(_, s)| *s >= pass_mark) keeps the passing pairs; collect them into a Vec.
- passed.sort_by_key(|p| std::cmp::Reverse(p.1)) sorts by score, highest first: Reverse flips the order of whatever it wraps.
- Finish with .iter().map(|(name, score)| format!("{name}: {score}")).collect().

## Explanation

Each step says what it does: filter, sort, format. Wrapping the key in std::cmp::Reverse is the idiomatic way to sort descending, and because the sort is stable, equal scores stay in their original order.
