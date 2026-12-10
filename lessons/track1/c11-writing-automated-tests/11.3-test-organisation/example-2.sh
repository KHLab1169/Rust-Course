$ tree tests
tests
├── common
│   └── mod.rs
└── checkout.rs
$ cat tests/common/mod.rs
pub fn cart() -> Vec<u32> {
    vec![1000, 250, 4999]
}
$ cat tests/checkout.rs
mod common;
use shop::total_with_tax;            // only the public API, by package name

#[test]
fn whole_cart_with_tax() {
    let total: u32 = common::cart().iter().map(|&c| total_with_tax(c)).sum();
    assert_eq!(total, 7130);
}
$ cargo test --test checkout
running 1 test
test whole_cart_with_tax ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out