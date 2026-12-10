# First response wins

Query two mirror servers (simulated with sleeps) using tokio::select!, print which mirror answered first, and check that the slower one was cancelled by giving it a print statement after its sleep.

## Hints

- async fn mirror(name: &'static str, ms: u64) -> &'static str prints after sleeping.
- Put both calls in select!, each with its own branch.
- The loser's print never appears, because select! drops it.

## Explanation

Cancellation by dropping is powerful but means a future can stop at any await point. Code that must finish once started (such as writing a file) should be spawned as its own task instead.

## Checklist

- Query two mirror servers (simulated with sleeps) using tokio::select!, print which mirror answered first, and check that the slower one was cancelled by giving it a print statement after its sleep
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
