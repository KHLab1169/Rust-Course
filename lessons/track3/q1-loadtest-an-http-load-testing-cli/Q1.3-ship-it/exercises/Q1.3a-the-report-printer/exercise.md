# The report printer

Write fn render(s: &Summary, elapsed: Duration) -> String producing the human report from the README, and fn render_json(...) using serde. Test the human output for a known summary.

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
