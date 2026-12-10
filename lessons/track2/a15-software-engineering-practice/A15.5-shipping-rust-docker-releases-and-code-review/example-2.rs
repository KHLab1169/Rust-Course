struct Check {
    name: &'static str,
    passed: bool,
    detail: &'static str,
}

fn gate(checks: &[Check]) -> Result<(), String> {
    let failed: Vec<String> = checks.iter().filter(|c| !c.passed).map(|c| format!("{} ({})", c.name, c.detail)).collect();
    for c in checks {
        println!("{} {}", if c.passed { "ok  " } else { "FAIL" }, c.name);
    }
    if failed.is_empty() { Ok(()) } else { Err(format!("{} check(s) failed: {}", failed.len(), failed.join(", "))) }
}

fn main() {
    let pull_request = [
        Check { name: "cargo fmt --check", passed: true, detail: "" },
        Check { name: "cargo clippy -- -D warnings", passed: false, detail: "needless_return in src/api.rs:41" },
        Check { name: "cargo test", passed: true, detail: "" },
        Check { name: "cargo deny check", passed: false, detail: "license GPL-3.0 not allowed for crate foo" },
    ];
    match gate(&pull_request) {
        Ok(()) => println!("mergeable"),
        Err(e) => println!("blocked: {e}"),
    }
}