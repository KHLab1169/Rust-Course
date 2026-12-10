$ cargo new --lib toolkit && cd toolkit && mkdir -p src/bin
$ find src -type f | sort
src/bin/report.rs
src/lib.rs
src/main.rs
$ cat src/lib.rs
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}
$ cat src/main.rs
fn main() {
    println!("{}", toolkit::word_count("the main binary uses the library"));
}
$ cat src/bin/report.rs
use toolkit::word_count;
fn main() {
    println!("report: {} words", word_count("a second binary, same library"));
}
$ cargo run --quiet
6
$ cargo run --quiet --bin report
report: 5 words