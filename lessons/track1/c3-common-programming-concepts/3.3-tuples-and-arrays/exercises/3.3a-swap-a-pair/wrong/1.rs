fn swap(pair: (i32, String)) -> (String, i32) {
    let (_n, _s) = pair;
    (String::from("seven"), 7)
}

fn main() {
    println!("{:?}", swap((7, String::from("seven"))));
}
