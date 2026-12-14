fn first_nonempty<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.is_empty() { a } else { b }
}

fn main() {
    let outer = String::from("outer");
    {
        let inner = String::from("");
        let r = first_nonempty(&inner, &outer);
        println!("{r}"); // used while both are alive
    }
}
