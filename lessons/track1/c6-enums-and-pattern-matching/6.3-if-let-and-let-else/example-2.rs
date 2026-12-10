fn port(text: &str) -> u16 {
    let Ok(p) = text.parse::<u16>() else {
        println!("bad port, using 8080");
    };
    p
}

fn main() {
    println!("{}", port("80a"));
}