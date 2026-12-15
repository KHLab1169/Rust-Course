//! Hidden tests for exercise Q2.2a, "Aggregate across runs".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn r(id: &str, verdict: Verdict, seconds: f64) -> CaseResult {
    CaseResult { id: id.into(), verdict, seconds }
}

fn fixture() -> Vec<Vec<CaseResult>> {
    use Verdict::*;
    vec![
        vec![r("cart::coupon", Failed, 0.2), r("cart::refund", Failed, 1.0), r("cart::add", Passed, 0.1), r("cart::wrap", Skipped, 0.0)],
        vec![r("cart::coupon", Passed, 0.4), r("cart::refund", Failed, 1.0), r("cart::add", Passed, 0.3), r("cart::wrap", Skipped, 0.0)],
        vec![r("cart::coupon", Failed, 0.3), r("cart::refund", Failed, 1.0), r("cart::add", Passed, 0.2), r("cart::wrap", Skipped, 0.0)],
    ]
}

/// The three-run fixture
#[test]
fn case_01() {
    let s = analyse(&fixture());
    let order: Vec<(&str, Class)> = s.iter().map(|t| (t.id.as_str(), t.class)).collect();
    assert_eq!(
        order,
        vec![("cart::coupon", Class::Flaky), ("cart::refund", Class::Broken), ("cart::add", Class::Stable), ("cart::wrap", Class::Stable)],
        "ids and classes, in order"
    );
    assert_eq!((s[0].passes, s[0].fails), (1, 2), "cart::coupon's passes and fails");
}

/// Averages and skips
#[test]
fn case_02() {
    let s = analyse(&fixture());
    let add = s.iter().find(|t| t.id == "cart::add").unwrap();
    assert!((add.avg_seconds - 0.2).abs() < 1e-9, "cart::add's avg_seconds: {}", add.avg_seconds);
    let wrap = s.iter().find(|t| t.id == "cart::wrap").unwrap();
    assert_eq!((wrap.passes, wrap.fails), (0, 0), "cart::wrap is only ever skipped");
    assert_eq!(wrap.avg_seconds, 0.0, "cart::wrap's avg_seconds");
}

/// Flaky tests by failure rate
#[test]
fn case_03() {
    use Verdict::*;
    let runs = vec![
        vec![r("low", Failed, 0.1), r("high", Failed, 0.1), r("mid", Failed, 0.1)],
        vec![r("low", Passed, 0.1), r("high", Failed, 0.1), r("mid", Passed, 0.1)],
        vec![r("low", Passed, 0.1), r("high", Passed, 0.1), r("mid", Failed, 0.1)],
        vec![r("low", Passed, 0.1), r("high", Failed, 0.1), r("mid", Passed, 0.1)],
    ];
    let ids: Vec<String> = analyse(&runs).into_iter().map(|t| t.id).collect();
    assert_eq!(ids, vec!["high", "mid", "low"], "flaky tests with fail rates 3/4, 2/4 and 1/4");
}

/// No runs
#[test]
fn case_04() {
    assert!(analyse(&[]).is_empty(), "analyse of no runs");
}
