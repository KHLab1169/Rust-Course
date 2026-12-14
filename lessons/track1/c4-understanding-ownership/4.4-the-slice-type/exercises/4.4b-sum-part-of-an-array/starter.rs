fn sum(values: &[i32]) -> i32 {
    todo!()
}

fn main() {
    let arr = [3, 1, 4, 1, 5, 9];
    println!("all: {}, first three: {}", sum(&arr), sum(&arr[..3]));
}
