fn shout(s: &mut String) {
    let _ = s.to_uppercase(); // makes a new String and throws it away
    s.push('!');
}

fn main() {
    let mut text = String::from("hello");
    shout(&mut text);
    println!("after: {text}");
}
