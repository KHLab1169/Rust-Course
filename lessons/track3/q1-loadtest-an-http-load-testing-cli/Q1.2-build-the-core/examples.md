# Examples for Q1.2

## Worked example: The summary statistics

The nearest-rank percentile method used here is simple and easy to explain in the README. For millions of samples, the hdrhistogram crate records latencies in fixed memory with configurable precision.

## Example 1: A concurrency-limited runner, measured with a fake target

All 200 requests ran, never more than 10 at a time, and the run took about 20 rounds of 20 ms, as the arithmetic predicts. The fake target made these properties checkable in milliseconds, including the error and 503 paths. The real app swaps in a reqwest-based target with the same trait.

## Example 2: Statistics tests for the edge cases

Five small tests pin down the behaviour users rely on: no data means no percentiles rather than a panic, errors never count as latencies, one request is its own p50 and p99, input order doesn't matter, and status counts come out sorted. With these in place, the statistics can be refactored or optimised without fear.
