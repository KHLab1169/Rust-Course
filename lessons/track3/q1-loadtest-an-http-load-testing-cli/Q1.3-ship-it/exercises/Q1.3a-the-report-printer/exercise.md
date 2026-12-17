# The report printer

Write fn render(s: &Summary, elapsed: Duration) -> String producing the human report from the README, and fn render_json(...) using serde. Test the human output for a known summary.

Write render here first; the tests check it against known summaries. Then, in your own project, add render_json with serde, and your own test.

Specification:
- struct Summary is written for you.
- pub fn render(s: &Summary, elapsed: Duration) -> String returns the report from the README: a Requests line, a Latency line and a Status codes line, in that order.
- On the Requests line, ok is total minus errors, the duration has two decimals, and the throughput is total divided by the elapsed seconds, rounded to a whole number.
- Latencies are whole milliseconds. A percentile that is None prints as n/a.
- The status codes are in ascending order, separated by ", ".
- How many spaces you put between the parts isn't checked.

Examples:
- 4 requests with 1 error in 2 seconds, a p50 of 20 ms, a p95 and p99 of 40 ms, and three replies with status 200 give these three lines:
- Requests:     4 (3 ok, 1 errors)   Duration: 2.00 s   Throughput: 2 req/s
- Latency:      p50 20 ms   p95 40 ms   p99 40 ms
- Status codes: 200 x 3
- 1000 requests with 2 errors in 2.41 seconds give "(998 ok, 2 errors)", "Duration: 2.41 s" and "Throughput: 415 req/s".

Edge cases: an elapsed time of zero must not print inf or NaN. A latency of 1.5 seconds prints as 1500 ms.

## Hints

- Throughput is total / elapsed.as_secs_f64().
- Format durations as whole milliseconds with as_millis().
- Derive Serialize on a separate JsonReport struct with plain numbers, so the JSON format is stable.

## Explanation

A separate JsonReport keeps the machine-readable format stable even if the internal Summary changes, which matters once people pipe your tool into dashboards or CI gates.

## Checklist

- Write fn render(s: &Summary, elapsed: Duration) -> String producing the human report from the README, and fn render_json(...) using serde
- An elapsed time of zero doesn't print inf or NaN
- The JSON comes from its own struct, so changing Summary doesn't change the format
- Test the human output for a known summary
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
