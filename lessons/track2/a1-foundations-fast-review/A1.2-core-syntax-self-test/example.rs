fn classify(nums: &[i32]) -> (i32, i32, Vec<i32>) {
    let mut evens = 0;
    let mut odds = 0;
    let mut negatives = Vec::new();
    for &n in nums {
        if n % 2 == 0 { evens += 1 } else { odds += 1 }
        if n < 0 { negatives.push(n) }
    }
    (evens, odds, negatives)
}

fn main() {
    let data = vec![4, -3, 7, 0, -10, 11];
    let (e, o, neg) = classify(&data);
    println!("{e} even, {o} odd, negatives {neg:?}, data still usable: {}", data.len());
}