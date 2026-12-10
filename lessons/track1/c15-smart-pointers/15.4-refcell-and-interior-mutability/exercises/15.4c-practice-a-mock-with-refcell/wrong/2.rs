use std::cell::RefCell;

pub trait Messenger {
    fn send(&self, msg: &str);
}

pub struct LimitTracker<'a, T: Messenger> {
    messenger: &'a T,
    max: usize,
}

impl<'a, T: Messenger> LimitTracker<'a, T> {
    pub fn new(messenger: &'a T, max: usize) -> LimitTracker<'a, T> {
        LimitTracker { messenger, max }
    }

    pub fn set_value(&mut self, value: usize) {
        let percent = value as f64 / self.max as f64;
        if percent >= 1.0 {
            self.messenger.send("Error: You are over your quota!");
        } else if percent >= 0.9 {
            self.messenger.send("Urgent warning: You've used up over 90% of your quota!");
        } else if percent >= 0.75 {
            self.messenger.send("Warning: You've used up over 75% of your quota!");
        }
    }
}

#[derive(Default)]
pub struct MockMessenger {
    sent: RefCell<Vec<String>>,
}

impl MockMessenger {
    pub fn new() -> MockMessenger {
        MockMessenger { sent: RefCell::new(Vec::new()) }
    }

    pub fn sent_messages(&self) -> Vec<String> {
        self.sent.borrow().iter().take(1).cloned().collect()
    }
}

impl Messenger for MockMessenger {
    fn send(&self, msg: &str) {
        self.sent.borrow_mut().push(String::from(msg));
    }
}
