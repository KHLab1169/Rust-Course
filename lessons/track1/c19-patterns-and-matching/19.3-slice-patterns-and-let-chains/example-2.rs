fn first_two(nums: &[i32]) -> (i32, i32) {
    match nums {
        [a, b, ..] => (*a, *b),
        [a] => (*a, 0),
    }
}

fn main() {
    println!("{:?}", first_two(&[1, 2, 3]));
}