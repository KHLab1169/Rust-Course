use std::cell::RefCell;
use std::rc::Rc;

struct Teller {
    ledger: Rc<RefCell<Vec<i64>>>,
}

impl Teller {
    fn deposit(&self, amount: i64) {
        let mut copy = self.ledger.borrow().clone();
        copy.push(amount);
    }
}

fn total(ledger: &RefCell<Vec<i64>>) -> i64 {
    ledger.borrow().iter().sum()
}

fn main() {
    let ledger = Rc::new(RefCell::new(Vec::new()));
    let a = Teller { ledger: Rc::clone(&ledger) };
    let b = Teller { ledger: Rc::clone(&ledger) };
    a.deposit(100);
    b.deposit(250);
    a.deposit(-40);
    println!("total = {}", total(&ledger));
}
