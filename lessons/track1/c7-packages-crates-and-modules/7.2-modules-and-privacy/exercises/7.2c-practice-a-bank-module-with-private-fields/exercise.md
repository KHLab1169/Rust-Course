# Practice: A bank module with private fields

Write a module bank with an Account type whose balance can only change through its methods.

Specification:
- Inside pub mod bank, define pub struct Account with a public owner: String and a private balance: i64.
- Account::new(owner) starts at 0.
- deposit(amount) adds; withdraw(amount) returns Err("insufficient funds") and changes nothing if amount is more than the balance, otherwise Ok(()).
- balance(&self) returns the balance.

Examples:
- after deposit(100) and withdraw(30), balance() is 70

Edge cases: withdrawing exactly the balance is allowed.

## Hints

- Code outside the module can't read balance directly; that is the point.
- Check before subtracting, so a refused withdrawal changes nothing.
- The tests reach the type through its path: bank::Account.

## Explanation

Making the field private and the methods public means every change goes through withdraw's check, so no code anywhere can make the balance wrong. Try a.balance = 5 in a test: the compiler refuses, which is the encapsulation working.
