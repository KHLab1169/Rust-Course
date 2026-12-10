use std::cell::RefCell;

pub trait Clock {
    fn now_hour(&self) -> u32;
}

pub trait Mailer {
    fn send(&self, to: &str, body: &str) -> Result<(), String>;
}

pub struct Reminder<C: Clock, M: Mailer> {
    clock: C,
    mailer: M,
}

impl<C: Clock, M: Mailer> Reminder<C, M> {
    pub fn new(clock: C, mailer: M) -> Self {
        Reminder { clock, mailer }
    }

    /// Sends reminders only during working hours; returns how many were sent.
    pub fn run(&self, overdue: &[(&str, &str)]) -> Result<usize, String> {
        let hour = self.clock.now_hour();
        if !(9..17).contains(&hour) {
            return Ok(0);
        }
        for (email, book) in overdue {
            self.mailer.send(email, &format!("Please return {book:?}"))?;
        }
        Ok(overdue.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FixedClock(u32);
    impl Clock for FixedClock {
        fn now_hour(&self) -> u32 { self.0 }
    }

    #[derive(Default)]
    struct FakeMailer {
        sent: RefCell<Vec<(String, String)>>,
        fail_for: Option<&'static str>,
    }
    impl Mailer for FakeMailer {
        fn send(&self, to: &str, body: &str) -> Result<(), String> {
            if self.fail_for == Some(to) {
                return Err(format!("mailbox {to} unavailable"));
            }
            self.sent.borrow_mut().push((to.into(), body.into()));
            Ok(())
        }
    }

    const OVERDUE: [(&str, &str); 2] = [("ada@example.com", "Dune"), ("bo@example.com", "Emma")];

    #[test]
    fn sends_during_working_hours() {
        let r = Reminder::new(FixedClock(10), FakeMailer::default());
        assert_eq!(r.run(&OVERDUE), Ok(2));
        let sent = r.mailer.sent.borrow();
        assert_eq!(sent[0], ("ada@example.com".to_string(), "Please return \"Dune\"".to_string()));
    }

    #[test]
    fn stays_quiet_at_night() {
        let r = Reminder::new(FixedClock(23), FakeMailer::default());
        assert_eq!(r.run(&OVERDUE), Ok(0));
        assert!(r.mailer.sent.borrow().is_empty());
    }

    #[test]
    fn reports_mailer_failures() {
        let mailer = FakeMailer { fail_for: Some("bo@example.com"), ..Default::default() };
        let r = Reminder::new(FixedClock(12), mailer);
        assert_eq!(r.run(&OVERDUE), Err("mailbox bo@example.com unavailable".into()));
        assert_eq!(r.mailer.sent.borrow().len(), 1);
    }
}