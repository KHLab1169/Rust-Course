use std::cell::Cell;

pub trait Clock {
    fn now_ms(&self) -> u64;
    fn sleep_ms(&self, ms: u64);
}

#[derive(Default)]
pub struct FakeClock {
    pub now: Cell<u64>,
}

impl Clock for FakeClock {
    fn now_ms(&self) -> u64 {
        self.now.get()
    }

    fn sleep_ms(&self, ms: u64) {
        self.now.set(self.now.get() + ms);
    }
}

#[derive(Debug, PartialEq)]
pub struct Timeout {
    pub waited_ms: u64,
    pub attempts: u32,
}

pub fn wait_until(clock: &impl Clock, timeout_ms: u64, poll_ms: u64, mut condition: impl FnMut() -> bool) -> Result<u32, Timeout> {
    todo!()
}
