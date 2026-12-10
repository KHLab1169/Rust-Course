$ cargo build
$ cargo build --release
$ ls -l target/debug/greeter target/release/greeter
# Typical result: the debug program is larger and the release
# program is smaller and faster.