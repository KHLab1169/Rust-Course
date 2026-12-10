$ rustup component add rustfmt clippy rust-analyzer
$ cargo fmt                  # format the whole project
$ cargo clippy -- -D warnings  # lint; treat warnings as errors (good in CI)
$ cargo test
$ cargo doc --open
# VS Code / RustRover / Zed / Neovim all use rust-analyzer for
# completion, inline types, go-to-definition and quick fixes.