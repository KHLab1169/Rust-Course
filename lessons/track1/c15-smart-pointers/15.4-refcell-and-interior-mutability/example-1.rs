use std::cell::RefCell;
use std::rc::Rc;

trait Messenger {
    fn send(&self, msg: &str);
}

struct LimitTracker<'a, T: Messenger> {
    messenger: &'a T,
    max: usize,
}

impl<'a, T: Messenger> LimitTracker<'a, T> {
    fn set_value(&self, value: usize) {
        let percent = value * 100 / self.max;
        if percent >= 100 {
            self.messenger.send("Error: you are over your quota!");
        } else if percent >= 75 {
            self.messenger.send("Warning: over 75% of your quota used");
        }
    }
}

struct MockMessenger {
    sent: RefCell<Vec<String>>,                // mutated through &self
}

impl Messenger for MockMessenger {
    fn send(&self, msg: &str) {
        self.sent.borrow_mut().push(msg.to_string());
    }
}

fn main() {
    let mock = MockMessenger { sent: RefCell::new(vec![]) };
    let tracker = LimitTracker { messenger: &mock, max: 100 };
    for v in [10, 80, 120] {
        tracker.set_value(v);
    }
    println!("recorded: {:?}", mock.sent.borrow());

    let shared = Rc::new(RefCell::new(vec![1, 2]));
    let a = Rc::clone(&shared);
    let b = Rc::clone(&shared);
    a.borrow_mut().push(3);
    b.borrow_mut().push(4);
    println!("everyone sees {:?} ({} owners)", shared.borrow(), Rc::strong_count(&shared));
}