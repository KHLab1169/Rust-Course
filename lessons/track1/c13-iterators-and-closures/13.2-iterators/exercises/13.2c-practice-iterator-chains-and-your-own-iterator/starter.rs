pub fn sum_of_odd_squares(values: &[i64]) -> i64 {
    todo!()
}

pub fn top_names(scores: &[(&str, u32)], min: u32) -> Vec<String> {
    todo!()
}

pub struct Collatz {
    next: Option<u64>,
}

impl Collatz {
    pub fn new(n: u64) -> Self {
        Collatz { next: Some(n) }
    }
}

impl Iterator for Collatz {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        todo!()
    }
}
