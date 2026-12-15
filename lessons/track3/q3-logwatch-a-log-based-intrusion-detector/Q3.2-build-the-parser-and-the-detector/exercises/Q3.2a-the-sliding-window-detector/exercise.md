# The sliding-window detector

Write observe for a Detector that keeps a sliding window of failure timestamps per IP and alerts when an IP reaches the threshold. Test a burst, a slow trickle that never alerts, and a reset after success.

Specification:
- Rule { max_failures, window_secs }, Alert { ip, failures, first, last }, Detector and Detector::new are written for you.
- pub fn observe(&mut self, ip: &str, failed: bool, ts: u64) -> Option<Alert>:
- A failure adds ts to the IP's window, then drops every timestamp that is window_secs or more older than ts.
- If the window then holds max_failures or more timestamps, observe returns an Alert with their count, the oldest as first and ts as last, and clears the IP's window. Otherwise it returns None.
- A success clears the IP's window and returns None. Each IP has its own window.

Examples:
- With max_failures 3 and window_secs 60, failures from one IP at 0, 10 and 20 give Some(Alert { ip, failures: 3, first: 0, last: 20 }) on the third, and a fourth at 21 gives None.

Edge cases: failures every 70 seconds never alert. A timestamp exactly window_secs old is dropped: failures at 0, 30 and 60 don't alert.

## Hints

- while let Some(&front) = q.front() { if ts.saturating_sub(front) >= window { q.pop_front(); } else { break; } }
- When q.len() >= max_failures, build the alert from q.front() and ts, then clear q.
- On success, remove the IP from the map.

## Explanation

Each IP keeps only timestamps inside the window, so memory stays bounded per active IP; production versions also evict idle IPs periodically. saturating_sub protects against out-of-order timestamps, which real logs do contain.
