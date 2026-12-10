# A bank transfer error

Create enum TransferError { InsufficientFunds { needed: u64, available: u64 }, AccountNotFound(String), SameAccount } with Display and Error, and a transfer function that returns it. Test that callers can match on InsufficientFunds and read the amounts.

## Hints

- Struct-like variants carry named data.
- Display should produce a sentence like "need 50, have 20".
- An empty impl std::error::Error for TransferError {} is enough when there is no source.

## Explanation

A UI can turn InsufficientFunds into "top up 30 dollars" because the numbers are data, not text buried in a message. That is the main advantage of typed errors over strings.

## Checklist

- Create enum TransferError { InsufficientFunds { needed: u64, available: u64 }, AccountNotFound(String), SameAccount } with Display and Error, and a transfer function that returns it
- Test that callers can match on InsufficientFunds and read the amounts
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
