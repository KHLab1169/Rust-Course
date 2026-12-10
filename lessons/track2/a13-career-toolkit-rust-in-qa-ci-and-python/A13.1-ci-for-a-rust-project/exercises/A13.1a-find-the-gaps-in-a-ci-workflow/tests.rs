//! Hidden tests for exercise A13.1a, "Find the gaps in a CI workflow".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Complete workflow
#[test]
fn case_01() {
    let wf = "name: CI\non: [push]\njobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: cargo fmt --check\n      - run: cargo clippy --all-targets -- -D warnings\n      - run: cargo test\n";
    assert_eq!(ci_gaps(wf), Vec::<&str>::new());
}

/// Only a build
#[test]
fn case_02() {
    let wf = "steps:\n  - uses: actions/checkout@v4\n  - run: cargo build\n";
    assert_eq!(ci_gaps(wf), vec!["format", "lint", "test"]);
}

/// Clippy that lets warnings pass
#[test]
fn case_03() {
    let wf = "steps:\n  - uses: actions/checkout@v4\n  - run: cargo fmt --check\n  - run: cargo clippy\n  - run: cargo test\n";
    assert_eq!(ci_gaps(wf), vec!["lint"]);
}

/// Comments and multi-step jobs
#[test]
fn case_04() {
    let wf = "steps:\n  # - uses: actions/checkout@v4\n  # - run: cargo test\n  - name: Lint\n    run: cargo clippy -- -D warnings\n  - run: cargo fmt --check\n";
    assert_eq!(ci_gaps(wf), vec!["test", "checkout"]);
}
