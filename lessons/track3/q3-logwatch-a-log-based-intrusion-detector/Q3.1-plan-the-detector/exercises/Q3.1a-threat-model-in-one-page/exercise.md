# Threat model in one page

Write a short threat model for logwatch, what it detects (password brute force, user enumeration), what it does not (attacks that do not log, distributed low-and-slow attempts), false positives to expect, and what the alert should contain.

## Hints

- Distributed attacks from many IPs each stay under a per-IP threshold.
- A user mistyping a password a few times should not trigger an alert.
- An alert needs enough detail to act on without opening the log.

## Explanation

Stating limits honestly is part of good security engineering, and the "failed then succeeded" signal is the highest-priority alert, since it may mean a password was guessed.

## Checklist

- Write a short threat model for logwatch, what it detects (password brute force, user enumeration), what it does not (attacks that do not log, distributed low-and-slow attempts), false positives to expect, and what the alert should contain
- You could explain each point out loud to someone else
