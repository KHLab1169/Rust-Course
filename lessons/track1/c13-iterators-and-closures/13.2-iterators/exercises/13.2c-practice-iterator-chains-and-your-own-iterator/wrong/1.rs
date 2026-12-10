pub fn sum_of_odd_squares(values: &[i64]) -> i64 {
    values.iter().filter(|&&v| v % 2 == 1).map(|v| v * v).sum()
}

pub fn top_names(scores: &[(&str, u32)], min: u32) -> Vec<String> {
    let mut kept: Vec<&(&str, u32)> = scores.iter().filter(|(_, s)| *s >= min).collect();
    kept.sort_by_key(|(_, s)| std::cmp::Reverse(*s));
    kept.into_iter().map(|(name, _)| name.to_string()).collect()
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
        let current = self.next?;
        self.next = match current {
            1 => None,
            n if n % 2 == 1 => Some(3 * n + 1),
            n => Some(n / 2),
        };
        Some(current)
    }
}
