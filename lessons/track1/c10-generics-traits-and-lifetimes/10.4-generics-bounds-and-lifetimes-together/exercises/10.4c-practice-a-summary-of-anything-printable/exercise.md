# Practice: A summary of anything printable

Write summarise(items, max) that lists up to max items and says how many more there are.

Specification:
- items: &[T] where T: Display.
- List the first max items joined with ", ".
- If there are more, add " and N more".
- With no items, return "nothing".

Examples:
- summarise(&["tea", "jam", "cake", "scones"], 2) returns "tea, jam and 2 more"
- summarise(&[1, 2], 5) returns "1, 2"

Edge cases: with max = 0 and three items the result is "3 more".

## Hints

- T: Display lets you call to_string() on every item.
- for item in items.iter().take(max) never goes past the end of the slice; push each item.to_string() into a Vec.
- Matching on (shown.is_empty(), hidden) covers the three shapes of the answer.

## Explanation

One generic function now summarises strings, numbers and your own types, as long as they implement Display. Matching on a tuple makes each output format a separate, readable arm.
