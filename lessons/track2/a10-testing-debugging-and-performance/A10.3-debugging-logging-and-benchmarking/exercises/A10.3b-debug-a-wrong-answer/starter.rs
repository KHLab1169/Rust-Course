fn second_largest(v: &[i32]) -> Option<i32> {
    let mut s = v.to_vec();
    s.sort();
    s.get(s.len() - 2).copied()
}

fn main() {
    println!("{:?}", second_largest(&[5, 5, 3]));
}
