use std::cell::RefCell;
use std::rc::Rc;

pub trait Messenger {
    fn send(&self, msg: &str);
}

pub fn check_quota(m: &dyn Messenger, used: u32, max: u32) {
    if used * 100 / max >= 90 {
        m.send("Warning: over 90% of quota used");
    }
}

struct MockMessenger {
    sent: RefCell<Vec<String>>,   // send takes &self, yet we record messages
}

impl Messenger for MockMessenger {
    fn send(&self, msg: &str) {
        self.sent.borrow_mut().push(String::from(msg));
    }
}

fn main() {
    let shared = Rc::new(RefCell::new(vec![1, 2]));
    let other = Rc::clone(&shared);
    other.borrow_mut().push(3);
    println!("{:?}", shared.borrow());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sends_warning() {
        let m = MockMessenger { sent: RefCell::new(vec![]) };
        check_quota(&m, 95, 100);
        assert_eq!(m.sent.borrow().len(), 1);
    }
}