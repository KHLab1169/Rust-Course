$ cargo test --doc
   Doc-tests temps
running 1 test
test src/lib.rs - Reading::parse (line 26) ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

$ cargo doc --no-deps 2>&1 | grep -A3 warning   # with #![warn(missing_docs)] and a new undocumented fn
warning: missing documentation for a method
  --> src/lib.rs:48:5
   |
48 |     pub fn to_kelvin(&self) -> f64 {

$ cargo doc --open                                # builds target/doc and opens it in a browser