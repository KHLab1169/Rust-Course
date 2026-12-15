//! Hidden tests for exercise 16.3a, "A shared inventory".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn stock_of(items: &[(&str, u32)]) -> Mutex<HashMap<String, u32>> {
    Mutex::new(items.iter().map(|&(k, v)| (k.to_string(), v)).collect())
}

/// Sells while in stock
#[test]
fn case_01() {
    let s = stock_of(&[("x", 2)]);
    assert!(sell(&s, "x"), "first sell of x, with 2 in stock");
    assert!(sell(&s, "x"), "second sell of x");
    assert!(!sell(&s, "x"), "third sell of x, with none left");
    assert_eq!(s.lock().unwrap()["x"], 0, "x's stock after selling out");
}

/// Missing items
#[test]
fn case_02() {
    let s = stock_of(&[("x", 1)]);
    assert!(!sell(&s, "missing"), "sell of an item that isn't stocked");
    assert!(!s.lock().unwrap().contains_key("missing"), "selling a missing item shouldn't add it");
}

/// Four threads, five apples
#[test]
fn case_03() {
    let stock = Arc::new(stock_of(&[("apple", 5), ("pear", 2)]));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let stock = Arc::clone(&stock);
            thread::spawn(move || (0..3).filter(|_| sell(&stock, "apple")).count())
        })
        .collect();
    let sold: usize = handles.into_iter().map(|h| h.join().unwrap()).sum();
    assert_eq!(sold, 5, "apples sold by 12 attempts on 5 apples");
    let s = stock.lock().unwrap();
    assert_eq!(s["apple"], 0, "apples left");
    assert_eq!(s["pear"], 2, "pears left");
}
