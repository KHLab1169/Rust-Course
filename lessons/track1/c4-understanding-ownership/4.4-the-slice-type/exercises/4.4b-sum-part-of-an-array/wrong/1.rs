fn sum(values: &[i32]) -> i32 {
    let mut total = 0;
    for i in 0..values.len() - 1 {
        total += values[i];
    }
    total
}

fn main() {
    let arr = [3, 1, 4, 1, 5, 9];
    println!("all: {}, first three: {}", sum(&arr), sum(&arr[..3]));
}
