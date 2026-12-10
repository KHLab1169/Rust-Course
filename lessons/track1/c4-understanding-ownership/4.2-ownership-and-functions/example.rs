fn takes_ownership(s: String) {
    println!("got {s}");
} // s is dropped here

fn gives_back(s: String) -> String {
    s // ownership moves out to the caller
}

fn main() {
    let s = String::from("hello");
    takes_ownership(s);
    // println!("{s}"); // error: s was moved into the function

    let t = String::from("world");
    let t = gives_back(t);
    println!("still have {t}");
}