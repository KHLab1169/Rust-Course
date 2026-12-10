pub fn increases(values: &[i32]) -> usize {
    values.windows(2).filter(|w| w[1] >= w[0]).count()
}

pub fn pairwise_diffs(a: &[i32], b: &[i32]) -> Vec<i32> {
    a.iter().zip(b).map(|(x, y)| y - x).collect()
}
