fn find_age(name: &str) -> Option<u32> {
    match name {
        "ada" => Some(36),
        "grace" => Some(85),
        "linus" => Some(56),
        _ => Some(0),
    }
}

fn main() {
    println!("{:?}", find_age("grace"));
    println!("{:?}", find_age("nobody"));
}
