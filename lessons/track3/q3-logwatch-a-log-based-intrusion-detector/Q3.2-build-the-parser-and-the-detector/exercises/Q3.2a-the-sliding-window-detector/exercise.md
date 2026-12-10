# The sliding-window detector

Write struct Detector { rule: Rule, windows: HashMap<String, VecDeque<u64>> } with fn observe(&mut self, ip: &str, failed: bool, ts: u64) -> Option<Alert>. Failures push the timestamp and drop ones older than the window; reaching the threshold returns an Alert once and clears that IP. A success clears the IP's window. Test a burst, a slow trickle that never alerts, and a reset after success.

## Hints

- while let Some(&front) = q.front() { if ts - front >= window { q.pop_front(); } else { break; } }
- When q.len() >= max_failures, build the alert from q.front() and q.back(), then clear q.
- On success, remove the IP from the map.

## Explanation

Each IP keeps only timestamps inside the window, so memory stays bounded per active IP; production versions also evict idle IPs periodically. saturating_sub protects against out-of-order timestamps, which real logs do contain.

## Checklist

- Write struct Detector { rule: Rule, windows: HashMap<String, VecDeque<u64>> } with fn observe(&mut self, ip: &str, failed: bool, ts: u64) -> Option<Alert>
- Failures push the timestamp and drop ones older than the window; reaching the threshold returns an Alert once and clears that IP
- A success clears the IP's window
- Test a burst, a slow trickle that never alerts, and a reset after success
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
