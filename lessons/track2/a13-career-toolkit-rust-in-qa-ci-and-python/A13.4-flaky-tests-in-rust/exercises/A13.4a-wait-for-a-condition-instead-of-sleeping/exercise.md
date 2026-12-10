# Wait for a condition instead of sleeping

Write wait_until(clock, timeout_ms, poll_ms, condition): the polling helper that replaces fixed sleeps in UI and API tests, with the clock injected so it can be tested instantly.

Specification:
- trait Clock { fn now_ms(&self) -> u64; fn sleep_ms(&self, ms: u64); } is given, with FakeClock, which only moves time forward when sleep_ms is called.
- Check condition() first; if it's true, return Ok(attempts), where attempts is how many times condition was called.
- Otherwise, if the time since the start plus poll_ms would pass timeout_ms, return Err(Timeout { waited_ms, attempts }); else sleep poll_ms and try again.
- Never sleep past the timeout.

Examples:
- a condition that becomes true on the 3rd call, with poll_ms 100: Ok(3), and the clock moved 200 ms
- a condition that never becomes true with timeout 1000 and poll 300: Err(Timeout { waited_ms: 900, attempts: 4 })

Edge cases: a condition that's already true returns Ok(1) without sleeping.

## Hints

- Record start = clock.now_ms() once, then loop.
- Count an attempt every time you call condition().
- Before sleeping, check whether waited + poll_ms would pass the timeout.

## Explanation

Fixed sleeps make tests both slow and flaky: too short fails on a busy CI machine, too long wastes minutes. Polling with a timeout waits only as long as needed, and injecting the clock makes the helper itself testable in microseconds. Playwright's auto-waiting and expect(...).toBeVisible() work on the same idea.
