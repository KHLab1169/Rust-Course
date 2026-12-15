# A shared bank ledger

Two Teller structs share one Rc<RefCell<Vec<i64>>> ledger. Write deposit, which records into the shared ledger, and total, which adds it up.

Specification:
- struct Teller { ledger: Rc<RefCell<Vec<i64>>> } is written for you.
- fn deposit(&self, amount: i64) adds amount to the end of the shared ledger. It takes &self, not &mut self.
- fn total(ledger: &RefCell<Vec<i64>>) -> i64 returns the sum of everything in the ledger.
- In main, two tellers share one ledger; print the total after both make deposits.

Examples:
- With tellers a and b on one ledger, a.deposit(100), b.deposit(250) and a.deposit(-40) leave the ledger as [100, 250, -40], and total(&ledger) is 310.

Edge cases: a withdrawal is a negative amount and is recorded as it is. The total of an empty ledger is 0.

## Hints

- Inside deposit, self.ledger.borrow_mut().push(amount);
- total is ledger.borrow().iter().sum().
- total(&ledger) works on an Rc<RefCell<...>> too: &Rc derefs to &RefCell.

## Explanation

Rc gives several owners, RefCell lets them change the value; together they are the single-threaded version of Arc<Mutex<T>>. Keep borrows short, since a borrow held across another call is how "already borrowed" panics happen.
