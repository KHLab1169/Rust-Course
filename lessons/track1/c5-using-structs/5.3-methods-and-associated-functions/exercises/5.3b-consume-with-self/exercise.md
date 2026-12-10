# Consume with self

Add a method into_report(self) -> String to Account that formats the owner and balance and consumes the account. Show that the account cannot be used after the call.

## Hints

- A method that takes self (not &self) takes ownership.
- Return format!("{}: {}", self.owner, self.balance).
- Try calling acc.balance() afterwards and read the move error.

## Explanation

Methods that take self are used when the object is transformed into something else, which is why their names often start with into_. The compiler then guarantees nobody uses the old value by mistake.

## Checklist

- Add a method into_report(self) -> String to Account that formats the owner and balance and consumes the account
- Show that the account cannot be used after the call
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
