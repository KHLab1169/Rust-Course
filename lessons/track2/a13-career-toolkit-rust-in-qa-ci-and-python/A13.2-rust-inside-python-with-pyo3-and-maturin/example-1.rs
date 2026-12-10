/// The part of a log parser worth moving to Rust: scan many lines, count failures per test.
/// No PyO3 here, so cargo test covers it and the wrapper stays tiny.
use std::collections::BTreeMap;

pub fn failures_per_test(log: &str) -> BTreeMap<&str, u32> {
    let mut counts = BTreeMap::new();
    for line in log.lines() {
        if let Some(rest) = line.strip_prefix("FAIL ") {
            let name = rest.split_whitespace().next().unwrap_or(rest);
            *counts.entry(name).or_insert(0) += 1;
        }
    }
    counts
}

fn main() {
    let log = "PASS test_login\nFAIL test_cart 2.1s\nPASS test_cart\nFAIL test_cart 1.9s\nFAIL test_search 0.4s";
    for (name, n) in failures_per_test(log) {
        println!("{name}: {n} failure(s)");
    }
}