fn swap(pair: (i32, String)) -> (String, i32) {
    let (n, s) = pair; // destructure: n is the number, s owns the text
    (s, n)
}

fn main() {
    println!("{:?}", swap((7, String::from("seven"))));
}