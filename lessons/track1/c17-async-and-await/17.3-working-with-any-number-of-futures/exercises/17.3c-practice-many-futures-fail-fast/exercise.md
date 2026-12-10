# Practice: Many futures, fail fast

Write try_all(tasks) that awaits a list of fallible futures in order and stops at the first error.

Specification:
- tasks: Vec<F> where F: Future<Output = Result<i32, String>>.
- Await them one after another; collect the values into Ok(Vec<i32>).
- On the first Err, return it straight away and don't await the remaining tasks.
- Also write async fn checked_div(a: i32, b: i32) -> Result<i32, String> returning Err("divide by zero") when b is 0.

Examples:
- try_all(vec![checked_div(6, 3), checked_div(9, 3)]) gives Ok(vec![2, 3])

Edge cases: an empty list gives Ok(vec![]).

The tests run your futures with a tiny block_on executor (no Tokio needed), so you can test async code with nothing but the standard library.

## Hints

- Loop over the tasks and .await each one.
- ? works on the awaited Result, ending try_all at the first Err.
- Futures that are never awaited never run, so stopping early really skips the rest.

## Explanation

Awaiting in a loop is sequential: each future runs only after the one before finishes. To run them at the same time you'd use join_all or a JoinSet, which the lesson covers; this version is right when later steps depend on earlier ones succeeding.
