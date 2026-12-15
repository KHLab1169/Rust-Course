macro_rules! html {
    ($text:literal) => { String::from($text) };
    // Add a rule for $tag:ident { ... }, and @items rules for the contents.
}

fn main() {
    println!("{}", html!("Hello"));
}
