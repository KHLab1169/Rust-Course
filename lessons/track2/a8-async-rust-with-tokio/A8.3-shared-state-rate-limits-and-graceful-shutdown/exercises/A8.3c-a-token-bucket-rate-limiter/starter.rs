use std::time::Duration;

pub struct TokenBucket {
    capacity: f64,
    tokens: f64,
    refill_per_sec: f64,
    last: Duration,
}

impl TokenBucket {
    pub fn new(capacity: u32, refill_per_sec: u32) -> Self {
        todo!()
    }

    pub fn try_acquire(&mut self, now: Duration) -> bool {
        todo!()
    }

    pub fn available(&mut self, now: Duration) -> u32 {
        todo!()
    }
}
