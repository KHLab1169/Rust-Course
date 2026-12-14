# Only the errors

Write report(results) that goes through a list of results with if let, listing the values that are there and counting the ones that are missing.

Specification:
- results is a &[Option<&str>]; return a String.
- For each Some(v), add a line "got v"; after the loop, add a last line "N missing" with the number of None values.
- Lines end with \n, except the last one.
- main is written for you: it prints the report.

Examples:
- For [Some("ok"), None, Some("done"), None, None], report returns "got ok\ngot done\n3 missing".

Edge cases: an empty list gives "0 missing", and a list with no None ends with "0 missing".

## Hints

- Loop with for r in results, then if let Some(v) = r { ... } else { ... }.
- Keep a String with String::new() and add to it with out.push_str(&format!("got {v}\n")).
- Count the None values with a counter in the else branch, and add the last line after the loop.

## Explanation

if let is a match with one arm you care about, and else covers the rest: here, the else is where the missing ones are counted. Returning the text instead of printing it is what lets the tests check it; main prints the same thing.
