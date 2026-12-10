use std::sync::Mutex;
use std::thread;
use std::time::Duration;

struct Account {
    id: usize,
    balance: Mutex<i64>,
}

/// Lock both accounts in id order, whichever way the money moves.
fn transfer(from: &Account, to: &Account, amount: i64) {
    let (first, second) = if from.id < to.id { (from, to) } else { (to, from) };
    let mut a = first.balance.lock().unwrap();
    thread::sleep(Duration::from_millis(1)); // widen the window a deadlock would need
    let mut b = second.balance.lock().unwrap();
    if first.id == from.id {
        *a -= amount;
        *b += amount;
    } else {
        *b -= amount;
        *a += amount;
    }
}

fn main() {
    let alice = Account { id: 1, balance: Mutex::new(100) };
    let bob = Account { id: 2, balance: Mutex::new(100) };
    thread::scope(|s| {
        s.spawn(|| (0..50).for_each(|_| transfer(&alice, &bob, 1)));
        s.spawn(|| (0..50).for_each(|_| transfer(&bob, &alice, 2)));
    });
    let (a, b) = (*alice.balance.lock().unwrap(), *bob.balance.lock().unwrap());
    println!("alice {a}, bob {b}, total {}", a + b);
}