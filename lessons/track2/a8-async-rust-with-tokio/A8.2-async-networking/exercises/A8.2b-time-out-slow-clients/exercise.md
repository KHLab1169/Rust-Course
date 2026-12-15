# Time out slow clients

Add a 5-second idle timeout to the echo server's handle function, so a client that sends nothing for 5 seconds is disconnected with a goodbye message.

## Hints

- Wrap lines.next_line() in tokio::time::timeout(Duration::from_secs(5), ...).
- Err(_) from timeout means the client was idle too long.
- Write the goodbye message, then return.

## Explanation

Without timeouts, idle or malicious clients can hold connections open forever and exhaust resources. Matching all four outcomes makes every way the read can end explicit.

## Checklist

- Add a 5-second idle timeout to the echo server's handle function, so a client that sends nothing for 5 seconds is disconnected with a goodbye message
- A silent client gets the goodbye message after about 5 seconds
- A client that keeps sending lines stays connected
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
