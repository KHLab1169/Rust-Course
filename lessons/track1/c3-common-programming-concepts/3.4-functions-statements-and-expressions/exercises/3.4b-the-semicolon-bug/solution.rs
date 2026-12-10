// Broken: fn double(n: i32) -> i32 { n * 2; }
// error[E0308]: mismatched types ... expected `i32`, found `()`
// help: remove this semicolon to return this value
fn double(n: i32) -> i32 {
    n * 2
}

fn main() {
    println!("{}", double(21));
}