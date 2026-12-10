$ cat src/main.rs
fn total(prices: &Vec<f64>) -> f64 {
    let mut sum = 0.0;
    for i in 0..prices.len() { sum = sum + prices[i]; }
    return sum;
}
fn main() { println!("{}", total(&vec![1.5, 2.5])); }
$ cargo clippy --quiet
warning: writing `&Vec` instead of `&[_]` involves a new object where a slice will do
 --> src/main.rs:1:18
  |
1 | fn total(prices: &Vec<f64>) -> f64 {
  |                  ^^^^^^^^^ help: change this to: `&[f64]`
warning: the loop variable `i` is only used to index `prices`
 --> src/main.rs:3:14
warning: manual implementation of an assign operation
 --> src/main.rs:3:32
  |
3 |     for i in 0..prices.len() { sum = sum + prices[i]; }
  |                                ^^^^^^^^^^^^^^^^^^^^^ help: replace it with: `sum += prices[i]`
warning: unneeded `return` statement
 --> src/main.rs:4:5
$ cargo fmt && cargo clippy --fix --allow-dirty --quiet && cat src/main.rs
fn total(prices: &[f64]) -> f64 {
    let mut sum = 0.0;
    for price in prices {
        sum += price;
    }
    sum
}
fn main() {
    println!("{}", total(&vec![1.5, 2.5]));
}