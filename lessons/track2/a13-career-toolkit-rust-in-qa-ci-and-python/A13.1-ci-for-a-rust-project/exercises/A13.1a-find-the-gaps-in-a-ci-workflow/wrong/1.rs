pub fn ci_gaps(workflow: &str) -> Vec<&'static str> {
    let lines: Vec<&str> = workflow.lines().map(str::trim).filter(|l| !l.starts_with('#')).collect();
    let runs: Vec<&str> = lines.iter().copied().filter(|l| l.starts_with("run:") || l.starts_with("- run:")).collect();
    let has_run = |a: &str, b: &str| runs.iter().any(|l| l.contains(a) && l.contains(b));
    let mut gaps = Vec::new();
    if !has_run("cargo fmt", "--check") {
        gaps.push("format");
    }
    if !has_run("cargo clippy", "cargo clippy") {
        gaps.push("lint");
    }
    if !has_run("cargo test", "cargo test") {
        gaps.push("test");
    }
    if !lines.iter().any(|l| l.contains("actions/checkout")) {
        gaps.push("checkout");
    }
    gaps
}
