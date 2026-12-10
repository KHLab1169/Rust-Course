/// Cheap rules a CI script can use to skip work: docs-only changes don't need the full test matrix.
fn checks_for(changed: &[&str]) -> Vec<&'static str> {
    let code = changed.iter().any(|f| f.ends_with(".rs") || f.ends_with("Cargo.toml") || f.ends_with("Cargo.lock"));
    let docs = changed.iter().any(|f| f.ends_with(".md"));
    let ci = changed.iter().any(|f| f.starts_with(".github/"));
    let mut checks = Vec::new();
    if code || ci {
        checks.extend(["fmt", "clippy", "test (linux)", "test (macos)", "test (windows)"]);
    }
    if docs && !code {
        checks.push("markdown links");
    }
    if changed.iter().any(|f| f.ends_with("Cargo.lock")) {
        checks.push("cargo audit");
    }
    checks
}

fn main() {
    println!("{:?}", checks_for(&["README.md"]));
    println!("{:?}", checks_for(&["src/lib.rs", "README.md"]));
    println!("{:?}", checks_for(&["Cargo.lock"]).len());
}