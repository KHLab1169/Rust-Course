fn shout(s: &mut String) {
    todo!()
}

fn main() {
    let mut text = String::from("hello");
    shout(&mut text);
    println!("after: {text}");
}
