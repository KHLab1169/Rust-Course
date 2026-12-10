$ cargo new hello_cargo
    Creating binary (application) `hello_cargo` package
$ cd hello_cargo
$ cat Cargo.toml
[package]
name = "hello_cargo"
version = "0.1.0"
edition = "2024"

[dependencies]
$ cargo run
   Compiling hello_cargo v0.1.0
    Finished `dev` profile [unoptimized + debuginfo]
     Running `target/debug/hello_cargo`
Hello, world!