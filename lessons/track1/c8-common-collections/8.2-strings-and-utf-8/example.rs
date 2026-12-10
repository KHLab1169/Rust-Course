fn main() {
    let mut s = String::from("foo");
    s.push_str("bar");
    s.push('!');
    let s2 = String::from("tic") + "-" + "tac";    // + takes ownership of the left side
    let s3 = format!("{s}/{s2}");                 // format! borrows everything

    let hello = "Здравствуйте";
    println!("{s3} | {} bytes, {} chars", hello.len(), hello.chars().count());
    // let h = hello[0];                           // error: strings cannot be indexed
    let first_two: String = hello.chars().take(2).collect();
    println!("first two chars: {first_two}, first 4 bytes: {}", &hello[0..4]);
    for b in "é".bytes() { print!("{b} "); }
    println!();
}