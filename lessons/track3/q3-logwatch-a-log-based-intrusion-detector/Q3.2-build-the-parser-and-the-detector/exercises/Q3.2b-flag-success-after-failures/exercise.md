# Flag success after failures

Extend the detector so a successful login from an IP with at least two recent failures returns an Alert with compromised_suspect set to true. Add a test.

Specification:
- Alert { ip, failures, compromised_suspect }, Detector { max, window, w } with new(max, window), and the helper prune(q, ts, window), which drops timestamps window or more older than ts, are written for you.
- pub fn observe(&mut self, ip: &str, failed: bool, ts: u64) -> Option<Alert>:
- A failure works as before: add ts, prune, and when the window holds max or more, return an Alert with compromised_suspect false and clear the window.
- A success removes the IP's window. If, after pruning it at ts, it held two or more failures, observe returns an Alert with that count and compromised_suspect true; otherwise None.

Examples:
- With max 10 and window 60, failures from x at 0 and 3 and then a success at 5 give Some(Alert { ip: "x", failures: 2, compromised_suspect: true }).

Edge cases: a success with no failures, or only one, gives None. Failures that are a full window old don't count. After a success, the IP starts again with no failures.

## Hints

- Before removing the IP on success, look at how many timestamps its window holds.
- self.w.remove(ip)? returns None straight away for an IP with no history.
- Only count failures still inside the window: prune the removed queue at ts first.

## Explanation

A burst of failures followed by a success from the same IP is a classic sign of a guessed password, so it deserves a louder alert than the failures alone. The ? on self.w.remove(ip) neatly returns None for IPs with no history.
