# Ship it

Follow a growing log file like tail -f, send alerts to stdout as JSON lines (and optionally a webhook), add a benchmark on a large synthetic log, and document safe deployment as a systemd service.

## Idea

A detector is only useful if it runs continuously. **Following** a log like `tail -f` means: open the file, seek to the end, read new lines as they're appended, and sleep briefly when there's nothing new. Real logs also **rotate**: logrotate renames `auth.log` to `auth.log.1` and creates a new file, or truncates the existing one. A robust follower notices when the file got **shorter** than its read position (truncation) or when the path now refers to a **different file** (its inode changed), and reopens from the start. Crates like `notify` replace polling with filesystem events.

**Alerts** should be machine-readable: one JSON object per line on stdout (`{"ts":..,"ip":..,"failures":..}`) composes with `jq`, log shippers and systemd's journal; an optional webhook (Slack, Discord, Teams) uses reqwest with a timeout and must never block detection, so it runs in its own task or thread with a bounded queue. A **benchmark** on a large synthetic log (millions of lines) shows the parser and detector keep up with a busy server.

Deploy it as a **systemd service** running as an unprivileged user with read access to the log (the `adm` group on Debian), with sandboxing options such as `ProtectSystem=strict` and `NoNewPrivileges=yes`, and `Restart=on-failure`. Document what it does, what it doesn't do, and that it should only watch systems you're authorised to monitor.

## How

- Follow: seek to end, read new lines, sleep when idle.
- Detect truncation (file shorter than position) and rotation (inode changed); reopen.
- Alerts as JSON lines; webhooks off the detection path with timeouts.
- Benchmark with a synthetic log of millions of lines.
- systemd unit: dedicated user, `adm` group, sandboxing, restart policy.

## Common mistakes

**Assuming the log file never changes identity.** Handle truncation and rotation.

**Sending webhooks inline.** A slow endpoint would stall detection; use a separate task with timeouts.

**Running as root.** Use a dedicated user with read access and systemd sandboxing.

## Key points

- Follow files like `tail -f`, handling partial lines, truncation and rotation.
- Emit alerts as JSON lines; send webhooks asynchronously.
- Benchmark on synthetic logs to prove it keeps up.
- Deploy as a sandboxed, unprivileged systemd service.
