#[derive(Debug)]
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

struct Color(u8, u8, u8);   // tuple struct
struct AlwaysEqual;         // unit-like struct

fn build_user(email: String, username: String) -> User {
    User { active: true, username, email, sign_in_count: 1 } // shorthand
}

fn main() {
    let u1 = build_user("ada@example.com".into(), "ada".into());
    let u2 = User { email: String::from("grace@example.com"), ..u1 };
    let black = Color(0, 0, 0);
    let _marker = AlwaysEqual;
    println!("{} {} {}", u2.username, u2.email, black.0);
    println!("{u2:?}");
}