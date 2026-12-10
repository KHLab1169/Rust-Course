# Examples for Q3.3

## Worked example: Following a file as it grows

Polling every 250 ms is simple and portable; the notify crate can wake you on file changes instead. A production version also handles log rotation, noticing when the file is replaced and reopening it. Emitting JSON lines lets other tools (jq, a SIEM, a chat webhook) consume alerts.

## Example 1: Following a file through appends and a truncation

The follower skipped the line that existed before it started, held back a half-written line until its newline arrived, and noticed when the file was truncated (as `logrotate` with `copytruncate` does), reopening from the start so the next line wasn't lost. The real tool polls forever and also compares inodes to catch rename-style rotation.

## Example 2: Running logwatch as a hardened systemd service

The service runs as its own unprivileged user in the `adm` group, which can read the log but nothing else matters: the filesystem is read-only to it, home directories are hidden and it can't gain privileges. The webhook URL comes from an environment file rather than the command line, so it doesn't appear in process listings. Alerts go to the journal as JSON lines.
