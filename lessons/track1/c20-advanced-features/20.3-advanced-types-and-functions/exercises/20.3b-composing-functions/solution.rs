fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    move |x| g(f(x))
}

fn slugify(s: &str) -> String {
    let trim = |s: String| s.trim().to_string();
    let lower = |s: String| s.to_lowercase();
    let dashes = |s: String| s.split_whitespace().collect::<Vec<_>>().join("-");
    let steps = compose(compose(trim, lower), dashes);
    steps(s.to_string())
}

fn main() {
    println!("{}", slugify("  Hello Rust World  "));
}
