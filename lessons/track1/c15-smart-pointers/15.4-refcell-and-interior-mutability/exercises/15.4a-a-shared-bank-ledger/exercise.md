# A shared bank ledger

Two Teller structs share one Rc<RefCell<Vec<i64>>> ledger. Each teller has deposit(&self, amount) that records into the shared ledger. Print the total after both tellers make deposits.

## Hints

- struct Teller { ledger: Rc<RefCell<Vec<i64>>> }
- Inside deposit, self.ledger.borrow_mut().push(amount);
- Sum with ledger.borrow().iter().sum::<i64>().

## Explanation

Rc gives several owners, RefCell lets them change the value; together they are the single-threaded version of Arc<Mutex<T>>. Keep borrows short, since a borrow held across another call is how "already borrowed" panics happen.

## Checklist

- Two Teller structs share one Rc<RefCell<Vec<i64>>> ledger
- Each teller has deposit(&self, amount) that records into the shared ledger
- Print the total after both tellers make deposits
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
