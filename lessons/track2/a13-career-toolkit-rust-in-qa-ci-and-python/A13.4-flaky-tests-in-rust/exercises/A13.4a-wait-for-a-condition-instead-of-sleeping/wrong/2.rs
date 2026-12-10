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
    let start = clock.now_ms();
    let mut attempts = 0;
    loop {
        if condition() {
            attempts += 1;
            return Ok(attempts);
        }
        let waited = clock.now_ms() - start;
        if waited + poll_ms > timeout_ms {
            return Err(Timeout { waited_ms: waited, attempts });
        }
        clock.sleep_ms(poll_ms);
    }
}
