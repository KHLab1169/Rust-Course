# Broadcast events to subscribers

Use tokio::sync::broadcast to send "deploy started", "deploy finished" events to three subscriber tasks that each print what they receive, and explain what happens to a subscriber that falls behind.

## Hints

- let (tx, _) = broadcast::channel(16); let mut rx = tx.subscribe();
- Subscribe before sending, or the early messages are missed.
- A slow receiver gets RecvError::Lagged(n) when it misses n messages.

## Explanation

Every subscriber gets its own copy of each message. The channel keeps only the last 16; a receiver that falls further behind gets Lagged and skips ahead rather than slowing everyone down.

## Checklist

- Use tokio::sync::broadcast to send "deploy started", "deploy finished" events to three subscriber tasks that each print what they receive, and explain what happens to a subscriber that falls behind
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
