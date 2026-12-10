fn shout(s: &mut String) {
    *s = s.to_uppercase();
    s.push('!');
}

fn main() {
    let mut text = String::from("hello");
    let r = &text;
    println!("before: {r}");   // last use of r
    shout(&mut text);          // now a mutable borrow is allowed
    println!("after: {text}");
    // If you print r after shout, rustc reports E0502:
    // cannot borrow `text` as mutable because it is also borrowed as immutable
}