use std::cell::RefCell;
use std::rc::Rc;

struct Teller {
    ledger: Rc<RefCell<Vec<i64>>>,
}

impl Teller {
    fn deposit(&self, amount: i64) {
        self.ledger.borrow_mut().push(amount);
    }
}

fn main() {
    let ledger = Rc::new(RefCell::new(Vec::new()));
    let a = Teller { ledger: Rc::clone(&ledger) };
    let b = Teller { ledger: Rc::clone(&ledger) };
    a.deposit(100);
    b.deposit(250);
    a.deposit(-40);
    println!("total = {}", ledger.borrow().iter().sum::<i64>());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_tellers_write() {
        let l = Rc::new(RefCell::new(vec![]));
        Teller { ledger: Rc::clone(&l) }.deposit(1);
        Teller { ledger: Rc::clone(&l) }.deposit(2);
        assert_eq!(*l.borrow(), vec![1, 2]);
    }
}