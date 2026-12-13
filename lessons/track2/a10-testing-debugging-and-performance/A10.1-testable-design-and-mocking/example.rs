use std::cell::RefCell;

pub trait Clock { fn hour(&self) -> u32; }
pub trait Mailer { fn send(&self, to: &str, body: &str); }

pub struct Reminder<C: Clock, M: Mailer> { clock: C, mailer: M }

impl<C: Clock, M: Mailer> Reminder<C, M> {
    pub fn new(clock: C, mailer: M) -> Self { Reminder { clock, mailer } }
    /// Sends the daily reminder, but never outside 8:00 to 20:00.
    pub fn run(&self, user: &str) -> bool {
        let h = self.clock.hour();
        if !(8..20).contains(&h) { return false; }
        self.mailer.send(user, "Time to study Rust!");
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FixedClock(u32);
    impl Clock for FixedClock { fn hour(&self) -> u32 { self.0 } }

    #[derive(Default)]
    struct SpyMailer { sent: RefCell<Vec<(String, String)>> }
    impl Mailer for &SpyMailer {
        fn send(&self, to: &str, body: &str) { self.sent.borrow_mut().push((to.into(), body.into())); }
    }

    #[test]
    fn sends_during_the_day() {
        let spy = SpyMailer::default();
        assert!(Reminder::new(FixedClock(9), &spy).run("noor"));
        assert_eq!(spy.sent.borrow()[0].0, "noor");
    }

    #[test]
    fn silent_at_night() {
        let spy = SpyMailer::default();
        assert!(!Reminder::new(FixedClock(23), &spy).run("noor"));
        assert!(spy.sent.borrow().is_empty());
    }
}