fn average(values: &[u32]) -> u32 {
    if values.is_empty() {
        panic!("average() called with no values; the caller must check first");
    }
    let mut total = 0;
    for v in values {
        total += v;
    }
    total / values.len() as u32
}

fn main() {
    println!("average of [3, 4, 8] = {}", average(&[3, 4, 8]));
    let readings: Vec<u32> = Vec::new();
    println!("average of nothing = {}", average(&readings));
    println!("never printed");
}