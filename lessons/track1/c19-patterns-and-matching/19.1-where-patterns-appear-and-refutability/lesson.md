# Where patterns appear and refutability

Patterns in match, if let, while let, for, let and function parameters, and why let needs irrefutable patterns while if let and let...else accept refutable ones.

## Idea

**Patterns** describe the shape of a value, and they appear in many more places than `match`. A `let` statement is a pattern: `let (x, y) = point;` destructures a tuple. Function parameters are patterns: `fn print(&(x, y): &(i32, i32))`. So are the targets of `for` loops (`for (i, item) in list.iter().enumerate()`), `if let`, `while let`, let-else, and closure parameters. Learning patterns once pays off everywhere.

Patterns come in two kinds. An **irrefutable** pattern matches any possible value of its type: `x`, `(a, b)` for a pair, `Point { x, y }`. A **refutable** pattern can fail to match: `Some(x)` does not match `None`, and `1..=5` does not match 9. Where a pattern appears decides which kind is allowed. `let`, function parameters and `for` loops require irrefutable patterns, because there is no sensible thing to do if they fail. `if let`, `while let`, let-else and `match` arms accept refutable ones, because they say what happens on failure.

The compiler enforces this: `let Some(x) = maybe;` alone is an error (use `if let` or let-else), and `if let x = 5` is a warning, because the condition is always true. Match arms are refutable patterns, except that the last arm often uses an irrefutable catch-all to make the match exhaustive.

## How

- Patterns appear in `let`, parameters, `for`, `if let`, `while let`, let-else, `match`, closures.
- Irrefutable: always match (`x`, `(a, b)`, struct destructuring).
- Refutable: may fail (`Some(x)`, literals, ranges).
- `let`/parameters/`for` need irrefutable; `if let`/`while let`/let-else/`match` handle refutable.
- Use let-else to bind a refutable pattern for the rest of a scope.
- `while let` suits a queue: `VecDeque` (from `std::collections`) has `push_back` to add at the end and `pop_front` to take from the front, which returns an Option. `while let Some(task) = queue.pop_front()` runs until the queue is empty.

## Common mistakes

**`let Some(x) = opt;`.** Use `if let`, let-else or `match`.

**Forgetting that parameters and `for` loops take patterns.** Destructuring there removes boilerplate.

**`if let` with an irrefutable pattern.** The condition is always true; just use `let`.

## Key points

- Patterns appear in let, parameters, for, if let, while let, let-else, match and closures.
- Irrefutable patterns always match; refutable ones may fail.
- Contexts without a failure branch require irrefutable patterns.
- let-else binds a refutable pattern with an explicit failure path.
