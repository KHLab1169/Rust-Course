# Only the errors

Given an array of Option<&str> results, use if let to print only the values that are Some, and count how many were None.

## Hints

- Loop with for r in results.
- if let Some(v) = r { println!(...) } else { missing += 1 }
- Print the count after the loop.

## Explanation

if let with else is equivalent to a two-arm match. Use it when one case is interesting and the other is a simple fallback.

## Checklist

- Given an array of Option<&str> results, use if let to print only the values that are Some, and count how many were None
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
