//! Hidden tests for exercise A6.1a, "Shrink a public API".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Made with new
#[test]
fn case_01() {
    let invoice = billing::Invoice::new(42, 10_000);
    assert_eq!(invoice.id(), 42, "id() of Invoice::new(42, 10_000)");
    assert_eq!(invoice.label(), "INV-00042 $115.00", "label() of Invoice::new(42, 10_000)");
}

/// The label is unchanged
#[test]
fn case_02() {
    assert_eq!(billing::Invoice::new(7, 999).label(), "INV-00007 $11.48", "label() of Invoice::new(7, 999)");
    assert_eq!(billing::Invoice::new(123_456, 0).label(), "INV-123456 $0.00", "label() of Invoice::new(123_456, 0)");
}

/// Private fields
// forbid: [["\\bpub\\s*(\\([^)]*\\)\\s*)?(id|total_cents)\\s*:", "a pub field of Invoice (make it private; new() sets it and id() reads it)"]]

/// Details stay inside
// forbid: [["\\bpub\\s+(const\\s+)?fn\\s+tax\\b", "pub fn tax (a user of the library doesn't need it)"], ["\\bpub\\s+(const\\s+)?fn\\s+internal_code\\b", "pub fn internal_code (a user of the library doesn't need it)"]]
