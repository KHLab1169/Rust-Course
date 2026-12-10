#[derive(Debug)]
struct User {
    name: String,
    email: String,
    active: bool,
    logins: u64,
}

fn new_user(name: String, email: String) -> User {
    User { name, email, active: true, logins: 0 }    // field init shorthand
}

#[derive(Debug)]
struct Rgb(u8, u8, u8);
#[derive(Debug)]
struct Meters(f64);
#[derive(Debug)]
struct Unit;

fn main() {
    let mut ada = new_user(String::from("Ada"), String::from("ada@example.com"));
    ada.logins += 3;

    let ben = User { name: String::from("Ben"), email: String::from("ben@example.com"), ..ada };
    println!("{ben:?}");
    println!("ada still has her name: {} (logins copied: {})", ada.name, ada.logins);

    let teal = Rgb(0, 128, 128);
    let height = Meters(1.82);
    println!("{teal:?} green={} | {height:?} = {} cm | {:?}", teal.1, height.0 * 100.0, Unit);
}