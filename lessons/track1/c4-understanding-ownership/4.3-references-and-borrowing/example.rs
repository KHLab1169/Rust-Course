fn calculate_length(s: &String) -> usize {
    s.len()                 // read through the reference
}

fn add_world(s: &mut String) {
    s.push_str(", world");  // change through the mutable reference
}

fn main() {
    let mut s = String::from("hello");
    let len = calculate_length(&s);
    add_world(&mut s);
    println!("{s} ({len} before)");

    let r1 = &s;
    let r2 = &s;            // many shared borrows are fine
    println!("{r1} {r2}");
    let r3 = &mut s;        // fine: r1 and r2 are no longer used
    r3.push('!');
    println!("{r3}");
}