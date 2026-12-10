# Examples for A4.2

## Worked example: The config error with thiserror

The derive writes the Display, Error, source and From code from the previous lesson. #[from] both converts with ? and sets source. Libraries should return concrete error types like this so callers can match on them.

## Example 1: The config error, rewritten with thiserror

The derive produced the same Display, Error and From implementations as the hand-written version in the previous lesson, from a few attributes. `#[from]` made `?` convert `io::Error`, and `#[source]` linked the parse error into the chain. Callers still match on variants, here to decide whether a failure is retryable.

## Example 2: Why callers need typed errors

Because the error is typed, the caller makes real decisions: wait and retry on rate limiting, skip missing resources, give up on anything else, without parsing message strings. The transparent variant passed the I/O error's own message straight through.
