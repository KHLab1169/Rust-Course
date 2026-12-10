fn b() -> i32 {
    let v = vec![1, 2, 3];
    v[10] // panics here
}

fn a() -> i32 {
    b() + 1
}

fn main() {
    println!("{}", a());
}
// With RUST_BACKTRACE=1 the backtrace lists, among library frames:
//   your_crate::b  at ./src/main.rs:3
//   your_crate::a  at ./src/main.rs:7
//   your_crate::main at ./src/main.rs:11