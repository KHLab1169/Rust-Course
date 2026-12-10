pub fn evens_squared(nums: &[i32]) -> Vec<i32> {
    let mut out = Vec::new();
    for n in nums {
        if n % 2 == 0 {
            out.push(n * n);
        }
    }
    out
}

pub fn total_len(words: &[&str]) -> usize {
    let mut total = 0;
    for w in words {
        total += w.len();
    }
    total
}

pub fn count_long(words: &[&str], min: usize) -> usize {
    let mut c = 0;
    for w in words {
        if w.len() >= min {
            c += 1;
        }
    }
    c
}
