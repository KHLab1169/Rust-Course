fn first_nonempty<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.is_empty() { b } else { a }
}

fn main() {
    let outer = String::from("outer");
    {
        let inner = String::from("");
        let r = first_nonempty(&inner, &outer);
        println!("{r}"); // used while both are alive
    }
    // Moving println!("{r}") here would fail with E0597,
    // because r might point into inner, which is gone.
}