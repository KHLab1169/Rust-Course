# Practice: Async functions that await each other

Write two async functions: price_with_tax(cents) and basket_total(prices).

Specification:
- async fn price_with_tax(cents: u64) -> u64 returns cents plus 15% tax, rounded down.
- async fn basket_total(prices: Vec<u64>) -> u64 awaits price_with_tax for each price in turn and adds the results.
- async fn first_over(prices: Vec<u64>, limit: u64) -> Option<u64> returns the first price whose taxed price is above limit.

Examples:
- price_with_tax(1000).await is 1150
- basket_total(vec![1000, 200]).await is 1380

Edge cases: an empty basket totals 0; calling an async fn without .await does nothing yet.

The tests run your futures with a tiny block_on executor (no Tokio needed), so you can test async code with nothing but the standard library.

## Hints

- An async fn returns a future; .await inside another async fn waits for it.
- Integer arithmetic cents * 115 / 100 rounds down.
- async fn bodies look like normal code: loops, early return and all.

## Explanation

async fn turns a function into one that returns a future, and nothing runs until something polls it. Here block_on does the polling; in a real program Tokio or the book's trpl crate does, and many futures can wait at the same time.
