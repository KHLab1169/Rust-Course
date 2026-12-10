struct Fibonacci {
    current: u64,
    next: u64,
}

impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let value = self.current;
        self.current = self.next;
        self.next = self.next.checked_add(value)?;       // stop instead of overflowing
        Some(value)
    }
}

fn fibonacci() -> Fibonacci {
    Fibonacci { current: 0, next: 1 }
}

fn main() {
    println!("{:?}", fibonacci().take(12).collect::<Vec<_>>());
    println!("first over 1000: {:?}", fibonacci().find(|&n| n > 1000));
    println!("sum of even ones below 4 million: {}", fibonacci().take_while(|&n| n < 4_000_000).filter(|n| n % 2 == 0).sum::<u64>());
    println!("how many fit in a u64: {}", fibonacci().count());
}