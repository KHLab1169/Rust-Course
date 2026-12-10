pub fn running_total(values: &[i32]) -> Vec<i32> {
    let mut totals = Vec::with_capacity(values.len());
    let mut sum = 0;
    for &v in values {
        totals.push(sum);
        sum += v;
    }
    totals
}

pub fn rotate_left(values: &mut [i32], k: usize) {
    if values.is_empty() {
        return;
    }
    let k = k % values.len();
    values.rotate_left(k);
}
