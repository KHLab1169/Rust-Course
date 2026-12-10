//! Hidden tests for exercise 7.4c, "Practice: Modules that use each other".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Price with tax
#[test]
fn case_01() {
    use inventory::item::Item;
    let tea = Item { name: "tea".into(), price: 10.0, qty: 1 };
    assert!((tea.price_with_tax() - 11.5).abs() < 1e-9, "price_with_tax for 10.0");
}

/// Total value
#[test]
fn case_02() {
    use inventory::item::Item;
    let items = [Item { name: "tea".into(), price: 10.0, qty: 2 }, Item { name: "jam".into(), price: 4.0, qty: 1 }];
    let t = inventory::total_value(&items);
    assert!((t - 27.6).abs() < 1e-9, "total_value gave {t}");
}

/// Empty
#[test]
fn case_03() {
    assert_eq!(inventory::total_value(&[]), 0.0);
}
