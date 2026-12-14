fn swap(pair: (i32, String)) -> (String, i32) {
    let (n, _s) = pair;
    (format!("{n}"), n) // the number, written as text
}

fn main() {
    println!("{:?}", swap((7, String::from("seven"))));
}
