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
- Test the human output for a known summary
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
