# A bank account

Write the methods of an Account: new, deposit, withdraw that refuses to overdraw, and balance.

Specification:
- Account is defined for you, with owner (String) and balance (i64).
- Account::new(owner: &str) returns an account for that owner with a balance of 0.
- deposit(&mut self, amount: i64) adds to the balance.
- withdraw(&mut self, amount: i64) -> bool takes the money out and returns true, or, if the balance is too small, changes nothing and returns false.
- balance(&self) -> i64 returns the balance.

Examples:
- After Account::new("Noor") and deposit(100), withdraw(30) returns true and balance() is 70.
- Then withdraw(500) returns false and balance() is still 70.

Edge cases: withdrawing the whole balance is allowed: it leaves 0.

## Hints

- new is an associated function: it has no self and returns Self { owner: owner.to_string(), balance: 0 }.
- Methods that change the account take &mut self; balance only reads, so it takes &self.
- In withdraw, check amount <= self.balance before subtracting anything.

## Explanation

The method signatures say what each one may do: &self reads, &mut self changes, and new builds a fresh value. Checking before subtracting keeps a refused withdrawal from changing anything, so the account is never in a half-changed state.
