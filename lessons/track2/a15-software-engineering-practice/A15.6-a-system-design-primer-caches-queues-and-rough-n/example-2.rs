struct TokenBucket {
    capacity: f64,
    tokens: f64,
    refill_per_sec: f64,
    last: f64,
}

impl TokenBucket {
    fn new(capacity: f64, refill_per_sec: f64) -> Self {
        TokenBucket { capacity, tokens: capacity, refill_per_sec, last: 0.0 }
    }

    fn allow(&mut self, now: f64) -> bool {
        self.tokens = (self.tokens + (now - self.last) * self.refill_per_sec).min(self.capacity);
        self.last = now;
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

fn main() {
    let mut bucket = TokenBucket::new(5.0, 2.0); // bursts of 5, then 2 per second
    let burst: Vec<bool> = (0..8).map(|_| bucket.allow(0.0)).collect();
    println!("8 requests at t=0: {} allowed", burst.iter().filter(|&&ok| ok).count());
    let later: Vec<bool> = [0.5, 1.0, 1.2, 3.0, 3.0, 3.0, 3.0, 3.0].iter().map(|&t| bucket.allow(t)).collect();
    println!("later requests:    {later:?}");
}