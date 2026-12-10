# Practice: A mock with RefCell

Write a test double that records messages, for the book's LimitTracker example.

Specification:
- The trait Messenger { fn send(&self, msg: &str); } and LimitTracker are given; note send takes &self, not &mut self.
- Write MockMessenger with a field sent: RefCell<Vec<String>>, a new() constructor, and impl Messenger that records each message.
- Also add sent_messages(&self) -> Vec<String> that returns a copy of what was sent.

Examples:
- a tracker with max 100: set_value(80) sends one warning that contains "75%"

Edge cases: set_value(50) sends nothing; set_value(100) sends an "Error" message.

## Hints

- send takes &self, so you can't push to a plain Vec field; RefCell allows changing it through a shared reference.
- borrow_mut() gives a mutable borrow checked at run time.
- sent_messages can return self.sent.borrow().clone().

## Explanation

RefCell moves the borrow rules from compile time to run time, which is exactly what test doubles need when an interface only offers &self. Breaking the rules (two borrow_mut at once) panics instead of failing to compile, so keep each borrow short.
