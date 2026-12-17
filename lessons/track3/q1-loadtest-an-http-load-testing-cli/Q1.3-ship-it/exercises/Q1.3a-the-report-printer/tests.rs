//! Hidden tests for exercise Q1.3a, "The report printer".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn summary(total: usize, errors: usize, millis: [Option<u64>; 3], statuses: &[(u16, usize)]) -> Summary {
    let [p50, p95, p99] = millis.map(|m| m.map(std::time::Duration::from_millis));
    Summary { total, errors, p50, p95, p99, statuses: statuses.iter().copied().collect() }
}

// The report's lines, with any run of spaces squeezed to one: the spacing isn't graded.
fn lines(report: &str) -> Vec<String> {
    report
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|line| !line.is_empty())
        .collect()
}

fn line_starting(report: &str, label: &str) -> String {
    lines(report)
        .into_iter()
        .find(|line| line.starts_with(label))
        .unwrap_or_else(|| panic!("the report has no line starting with {label:?}. Your report:\n{report}"))
}

/// The requests line
#[test]
fn case_01() {
    let s = summary(4, 1, [Some(20), Some(40), Some(40)], &[(200, 3)]);
    let report = render(&s, std::time::Duration::from_secs(2));
    assert_eq!(
        line_starting(&report, "Requests:"),
        "Requests: 4 (3 ok, 1 errors) Duration: 2.00 s Throughput: 2 req/s",
        "4 requests with 1 error in 2 seconds"
    );
}

/// The latency line
#[test]
fn case_02() {
    let s = summary(4, 1, [Some(20), Some(40), Some(40)], &[(200, 3)]);
    let report = render(&s, std::time::Duration::from_secs(2));
    assert_eq!(line_starting(&report, "Latency:"), "Latency: p50 20 ms p95 40 ms p99 40 ms", "p50 20 ms, p95 40 ms, p99 40 ms");
}

/// The status codes line
#[test]
fn case_03() {
    let s = summary(1000, 2, [Some(21), Some(48), Some(97)], &[(503, 2), (200, 990), (404, 6)]);
    let report = render(&s, std::time::Duration::from_secs(2));
    assert_eq!(
        line_starting(&report, "Status codes:"),
        "Status codes: 200 x 990, 404 x 6, 503 x 2",
        "990 replies with 200, 6 with 404 and 2 with 503"
    );
}

/// Three lines, as in the README
#[test]
fn case_04() {
    let s = summary(1000, 2, [Some(21), Some(48), Some(97)], &[(200, 998)]);
    let report = render(&s, std::time::Duration::from_millis(2410));
    assert_eq!(
        lines(&report),
        [
            "Requests: 1000 (998 ok, 2 errors) Duration: 2.41 s Throughput: 415 req/s",
            "Latency: p50 21 ms p95 48 ms p99 97 ms",
            "Status codes: 200 x 998",
        ],
        "the README's example: 1000 requests with 2 errors in 2.41 seconds"
    );
}

/// Latencies over a second
#[test]
fn case_05() {
    let s = summary(10, 0, [Some(900), Some(1500), Some(2250)], &[(200, 10)]);
    let report = render(&s, std::time::Duration::from_secs(5));
    assert_eq!(
        line_starting(&report, "Latency:"),
        "Latency: p50 900 ms p95 1500 ms p99 2250 ms",
        "p50 900 ms, p95 1500 ms, p99 2250 ms"
    );
}

/// No latencies at all
#[test]
fn case_06() {
    let s = summary(3, 3, [None, None, None], &[]);
    let report = render(&s, std::time::Duration::from_secs(1));
    assert_eq!(line_starting(&report, "Latency:"), "Latency: p50 n/a p95 n/a p99 n/a", "every request failed, so there are no percentiles");
    assert!(line_starting(&report, "Requests:").starts_with("Requests: 3 (0 ok, 3 errors)"), "3 requests, all errors. Your report:\n{report}");
}

/// An elapsed time of zero
#[test]
fn case_07() {
    let s = summary(4, 0, [Some(1), Some(1), Some(1)], &[(200, 4)]);
    let report = render(&s, std::time::Duration::ZERO);
    let lower = report.to_lowercase();
    assert!(!lower.contains("inf") && !lower.contains("nan"), "an elapsed time of zero must not print inf or NaN. Your report:\n{report}");
    assert!(line_starting(&report, "Requests:").starts_with("Requests: 4 (4 ok, 0 errors)"), "4 requests, no errors. Your report:\n{report}");
}
