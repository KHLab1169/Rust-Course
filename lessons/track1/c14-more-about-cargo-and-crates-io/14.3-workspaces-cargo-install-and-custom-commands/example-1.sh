$ cat Cargo.toml
[workspace]
members = ["adder", "add_one"]
resolver = "3"

[workspace.package]
edition = "2024"
version = "0.1.0"
$ cat adder/Cargo.toml
[package]
name = "adder"
version.workspace = true
edition.workspace = true

[dependencies]
add_one = { path = "../add_one" }
$ cat add_one/src/lib.rs
pub fn add_one(x: i32) -> i32 { x + 1 }
$ cat adder/src/main.rs
fn main() { println!("10 plus one is {}", add_one::add_one(10)); }
$ cargo run -p adder --quiet
10 plus one is 11
$ ls
Cargo.lock  Cargo.toml  add_one  adder  target