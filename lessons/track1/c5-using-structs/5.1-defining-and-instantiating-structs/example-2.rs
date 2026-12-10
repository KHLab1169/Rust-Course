#[derive(Debug)]
struct Config {
    host: String,
    port: u16,
}

fn main() {
    let base = Config { host: String::from("localhost"), port: 8080 };
    let other = Config { port: 9090, ..base };
    println!("{other:?} and {base:?}");
}