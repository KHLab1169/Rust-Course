fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    move |x| todo!()
}

fn slugify(s: &str) -> String {
    todo!()
}
fn main() {
    println!("{}", slugify("  Hello Rust World  "));
}
