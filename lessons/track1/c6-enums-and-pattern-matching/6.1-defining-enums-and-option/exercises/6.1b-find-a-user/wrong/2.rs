fn find_age(name: &str) -> Option<u32> {
    match name {
        "ada" => Some(36),
        "grace" => Some(56),
        "linus" => Some(85),
        _ => None,
    }
}

fn main() {
    println!("{:?}", find_age("grace"));
    println!("{:?}", find_age("nobody"));
}
