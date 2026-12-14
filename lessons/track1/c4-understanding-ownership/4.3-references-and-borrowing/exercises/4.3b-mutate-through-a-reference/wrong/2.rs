fn shout(s: &mut String) {
    *s = s.to_uppercase();
}

fn main() {
    let mut text = String::from("hello");
    shout(&mut text);
    println!("after: {text}");
}
