fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    move |x| g(f(x))
}

fn main() {
    let trim = |s: String| s.trim().to_string();
    let lower = |s: String| s.to_lowercase();
    let dashes = |s: String| s.split_whitespace().collect::<Vec<_>>().join("-");
    let slugify = compose(compose(trim, lower), dashes);
    println!("{}", slugify("  Hello Rust World  ".to_string()));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn composes() {
        let inc_then_double = compose(|x: i32| x + 1, |x: i32| x * 2);
        assert_eq!(inc_then_double(3), 8);
    }
}