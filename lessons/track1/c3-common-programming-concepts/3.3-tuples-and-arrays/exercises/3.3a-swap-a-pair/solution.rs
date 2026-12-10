fn main() {
    let pair = (7, String::from("seven"));
    let (n, s) = pair; // destructure: n is 7, s owns the text
    let swapped = (s, n);
    println!("{:?}", swapped);
}