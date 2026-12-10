# Flag success after failures

Extend the detector so a successful login from an IP that had at least two recent failures returns a high-severity Alert with a flag compromised_suspect set to true. Add a test.

## Hints

- Before removing the IP on success, look at how many timestamps its window holds.
- Add a severity or compromised_suspect field to Alert.
- Only count failures still inside the window.

## Explanation

A burst of failures followed by a success from the same IP is a classic sign of a guessed password, so it deserves a louder alert than the failures alone. The ? on self.w.remove(ip) neatly returns None for IPs with no history.

## Checklist

- Extend the detector so a successful login from an IP that had at least two recent failures returns a high-severity Alert with a flag compromised_suspect set to true
- Add a test
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
