pub fn evens_squared(nums: &[i32]) -> Vec<i32> {
    nums.iter().filter(|n| *n % 2 == 0).map(|n| n * n).collect()
}

pub fn total_len(words: &[&str]) -> usize {
    words.iter().map(|w| w.len()).sum()
}

pub fn count_long(words: &[&str], min: usize) -> usize {
    words.iter().filter(|w| w.len() >= min).count()
}