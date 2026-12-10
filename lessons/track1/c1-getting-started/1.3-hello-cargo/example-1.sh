$ cargo new hello_cargo
    Creating binary (application) `hello_cargo` package
$ cd hello_cargo && find . -not -path './.git*' -type f | sort
./Cargo.toml
./src/main.rs
$ cat Cargo.toml
[package]
name = "hello_cargo"
version = "0.1.0"
edition = "2024"

[dependencies]
$ cargo run
   Compiling hello_cargo v0.1.0 (~/hello_cargo)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.76s
     Running `target/debug/hello_cargo`
Hello, world!
$ cargo check
    Checking hello_cargo v0.1.0 (~/hello_cargo)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.03s
$ cargo build --release && ls target/release/hello_cargo
   Compiling hello_cargo v0.1.0 (~/hello_cargo)
    Finished `release` profile [optimized] target(s) in 0.15s
target/release/hello_cargo