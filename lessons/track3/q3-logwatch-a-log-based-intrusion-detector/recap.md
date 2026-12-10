# Recap: logwatch: a log-based intrusion detector

## Summary

- Define the detection rule and its limits first; monitor only systems you own or are authorised to monitor.
- A compiled regex in a LazyLock static parses lines quickly; unknown lines are skipped.
- A per-IP VecDeque sliding window detects bursts in bounded memory; a success resets the IP.
- Success after recent failures is the highest-priority signal.
- Follow files like tail -f, emit JSON alerts, benchmark on synthetic logs, and deploy with least privilege.

## Functions

| Call | What it does |
| --- | --- |
| Regex::new(pattern) / re.captures(line) | Compile and match a regular expression. |
| LazyLock<Regex> | Compile a regex once, on first use. |
| VecDeque::push_back / pop_front | Sliding-window bookkeeping. |
| file.seek(SeekFrom::End(0)) | Start reading at the end of a file. |
| reader.read_line(&mut s) | Read the next line, returning 0 at end of file. |
| systemd unit with ProtectSystem=strict | Run the tool safely as a service. |

## Next

The Web and systems projects start with W1, a JSON API backed by SQLite.

## Explore further

- Add a distributed-attack rule that counts failures per username across all IPs.
- Send alerts to a chat webhook with reqwest, with rate limiting so a big attack does not flood the channel.

## Repository

logwatch

## For your CV

- Built logwatch, a Rust log-based intrusion detector that parses SSH auth logs at [N] lines/s and flags brute-force bursts and suspicious successful logins with a sliding-window algorithm.
- Deployed it as a sandboxed systemd service on a self-hosted server, with property and fixture tests covering parsing and detection.
