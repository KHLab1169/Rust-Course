# Fix the compile errors

This code does not compile: let total = 0; total = total + 5; println!("{total}");. Fix it in two different ways: once with mut and once with shadowing.

## Hints

- The error says you cannot assign twice to an immutable variable.
- Way one: declare it as let mut total.
- Way two: write let total = total + 5; to make a new variable.

## Explanation

Both print 5. Prefer shadowing when you are transforming a value once (especially to a new type) and mut when a value genuinely changes over time, like a counter in a loop.

## Checklist

- This code does not compile: let total = 0; total = total + 5; println!("{total}");
- Fix it in two different ways: once with mut and once with shadowing
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
