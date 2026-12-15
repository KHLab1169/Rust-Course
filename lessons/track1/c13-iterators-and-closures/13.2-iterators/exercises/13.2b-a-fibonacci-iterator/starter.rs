struct Fib {
    // The current pair of numbers.
}

impl Fib {
    fn new() -> Self {
        todo!()
    }
}

impl Iterator for Fib {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        todo!()
    }
}

fn first_over(limit: u64) -> Option<u64> {
    todo!()
}

fn main() {
    println!("{:?}", Fib::new().take(10).collect::<Vec<_>>());
    println!("{:?}", first_over(1_000_000));
}
