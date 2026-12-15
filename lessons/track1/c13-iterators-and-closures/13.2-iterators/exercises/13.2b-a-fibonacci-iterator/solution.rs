struct Fib {
    a: u64,
    b: u64,
}

impl Fib {
    fn new() -> Self {
        Fib { a: 0, b: 1 }
    }
}

impl Iterator for Fib {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let out = self.a;
        self.a = self.b;
        self.b += out;
        Some(out)
    }
}

fn first_over(limit: u64) -> Option<u64> {
    Fib::new().find(|&n| n > limit)
}

fn main() {
    println!("{:?}", Fib::new().take(10).collect::<Vec<_>>());
    println!("{:?}", first_over(1_000_000));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_ten() {
        assert_eq!(Fib::new().take(10).collect::<Vec<_>>(), vec![0, 1, 1, 2, 3, 5, 8, 13, 21, 34]);
        assert_eq!(first_over(1_000_000), Some(1346269));
    }
}
