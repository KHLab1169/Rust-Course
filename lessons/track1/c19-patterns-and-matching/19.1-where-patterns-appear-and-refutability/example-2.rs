fn main() {
    let maybe_name: Option<&str> = None;
    let Some(name) = maybe_name;
    println!("{name}");
}