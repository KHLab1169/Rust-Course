# Examples for Q3.1

## Worked example: The events and the rule

Working with timestamps as seconds keeps the detector independent from clocks and dates, so tests can feed events with chosen times. The IP addresses above are from documentation ranges reserved for examples. Only point the tool at logs you are allowed to read.

## Example 1: Syslog timestamps without a year

Three failures two seconds apart straddle midnight on New Year's Eve. With rollover handling the gaps are 1 and 2 seconds, so a burst rule would fire; parsed naively, January 1st lands in the same year as the December lines and the gap becomes almost minus a year, hiding the attack. Attackers don't stop for holidays, so this edge case is worth handling.

## Example 2: Sliding windows catch what fixed buckets miss

The burst of seven failures in 16 seconds split into four in the first minute and three in the second, so per-minute buckets never reached five. The sliding window looks at any five consecutive failures and saw them within 11 seconds. A slow trickle of one failure every 40 seconds correctly doesn't trigger the rule.
