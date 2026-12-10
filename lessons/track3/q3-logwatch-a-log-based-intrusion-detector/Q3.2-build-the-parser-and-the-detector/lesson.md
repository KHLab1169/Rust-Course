# Build the parser and the detector

Parse log lines with a compiled regex into events, then detect bursts with a per-IP sliding window of timestamps in a VecDeque, clearing an IP's history after a successful login.

## Idea

The detector combines two parts. The **parser** turns lines into events with a regular expression compiled **once** (in a `LazyLock<Regex>` static), because compiling a regex is far more expensive than matching; with the `regex` crate, matching runs in linear time, so hostile input can't make it hang. Lines that don't match (other services, other messages) return `None` and are ignored.

The **detector** keeps, for each IP, a `VecDeque<u64>` of recent failure timestamps: on each failure, push the new time to the back, pop times older than the window from the front, and alert when the queue holds N or more. This is a classic **sliding window**: each timestamp is pushed and popped once, so the work per event is constant on average. On a successful login from an IP, remove its history. Track which IPs are already **in alert** so a burst produces one alert, re-arming once the window has emptied.

Memory must stay bounded on a long-running service: an attacker can rotate through thousands of addresses. Remove an IP's entry when its queue empties, and optionally cap the map size. Test the detector with event sequences rather than files: exactly-at-the-boundary timing, reset after success, re-alerting after a quiet period, and many IPs at once.

## How

- `static RE: LazyLock<Regex>`; `RE.captures(line)?` → `Option<Event>`.
- Per IP: `VecDeque<u64>`; push back, pop expired from front, alert when `len() >= n`.
- Remove history on success; remove empty queues to bound memory.
- Alert once per burst; re-arm when the window clears.
- Test with sequences: boundaries, resets, re-alerts, many IPs.

## Common mistakes

**Compiling the regex inside the loop.** Compile once in a `LazyLock` static.

**Unbounded per-IP state.** Remove empty or reset entries so memory stays bounded.

**Alerting on every failure after the threshold.** One alert per burst; re-arm later.

## Key points

- A compiled regex turns lines into events; non-matching lines are ignored.
- A per-IP VecDeque implements the sliding window in constant time per event.
- Reset on success, de-duplicate alerts, bound memory.
- Test with event sequences, not files.
