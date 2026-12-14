# Consume with self

Write into_report(self), a method that turns an Account into a short report and uses the account up.

Specification:
- Account is defined for you, with owner (String) and balance (i64).
- into_report takes self (not &self) and returns a String in the form "OWNER: BALANCE".

Examples:
- An account for Noor with a balance of 70 gives "Noor: 70".

Edge cases: a negative balance shows its sign: "Sam: -5".

Then try it in main: use the account after calling into_report and read the error. That part isn't graded.

## Hints

- The method signature is fn into_report(self) -> String, inside impl Account.
- format!("{}: {}", self.owner, self.balance) builds the text.
- The into_ name is a convention: it tells readers the method consumes the value.

## Explanation

Taking self moves the account into the method, so after acc.into_report() the variable acc can't be used: the compiler reports "value used after move". That's useful when a value should only be turned into something else once, like a builder becoming the thing it builds.
