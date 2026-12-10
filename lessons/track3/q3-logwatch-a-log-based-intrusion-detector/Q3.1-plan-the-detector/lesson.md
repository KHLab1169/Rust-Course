# Plan the detector

Choose the log format to support (OpenSSH auth.log), define the detection rule (N failures from one IP within W seconds), plan alert outputs, and note the ethical limits, monitoring only systems you own or are authorised to monitor.

## Idea

**logwatch** reads authentication logs and raises an alert when one IP address fails to log in too often within a short time, a classic brute-force signal, like a minimal fail2ban. Start with one well-defined format: OpenSSH lines in `/var/log/auth.log` (Debian/Ubuntu) or `/var/log/secure` (RHEL), such as `Failed password for invalid user admin from 203.0.113.9 port 51240 ssh2`. On systemd machines the same lines are available from `journalctl -u ssh -o short`.

The detection **rule** has two parameters: N failures from one IP within a window of W seconds. Use a **sliding window** (the last W seconds before each event), not fixed buckets ("per minute"), because a burst that straddles a bucket boundary would be missed. Decide the details explicitly: alert once per burst rather than on every further failure, and **reset** an IP's history after a successful login so a user who mistyped twice isn't flagged later. Timestamps need care: syslog lines omit the **year**, so the parser must assume the current year and handle the December-to-January rollover.

There are **ethical and legal limits**: monitor only systems you own or are explicitly authorised to monitor, treat IP addresses as personal data where privacy law says so, and keep the tool detection-only (alerts, not automatic attacks back). Blocking, if added, should go through the system's firewall with allow-lists for your own addresses.

## How

- Support one log format well; read files or `journalctl` output.
- Rule: N failures per IP within a sliding window of W seconds.
- Alert once per burst; reset an IP after a successful login.
- Parse syslog timestamps with an assumed year and handle rollover.
- Monitor only authorised systems; detection first, blocking via the firewall.

## Common mistakes

**Fixed time buckets.** Bursts across boundaries slip through; use sliding windows.

**Ignoring the missing year in syslog.** New Year's Eve breaks naive parsing.

**Monitoring systems you don't own.** Get authorisation; keep the tool detection-first.

## Key points

- One log format, parsed well, beats many parsed loosely.
- N failures within a sliding window of W seconds per IP.
- Alert once per burst; reset after successful logins.
- Handle syslog's missing year; stay within ethical and legal limits.
