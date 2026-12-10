/// Turn the summary lines of `cargo test` into one status line for a CI job or chat message.
fn summarise(output: &str) -> String {
    let (mut passed, mut failed, mut ignored) = (0, 0, 0);
    let mut failures = Vec::new();
    for line in output.lines() {
        if let Some(rest) = line.strip_prefix("test result: ") {
            // "FAILED. 1 passed; 1 failed; ..." -> drop the "FAILED. " or "ok. " prefix
            let counts = rest.split_once(". ").map_or(rest, |(_, r)| r);
            for part in counts.split(';') {
                let mut words = part.split_whitespace();
                let (Some(n), Some(kind)) = (words.next(), words.next()) else { continue };
                let n: u32 = n.parse().unwrap_or(0);
                match kind {
                    "passed" => passed += n,
                    "failed" => failed += n,
                    "ignored" => ignored += n,
                    _ => {}
                }
            }
        } else if let Some(name) = line.strip_prefix("test ").and_then(|l| l.strip_suffix(" ... FAILED")) {
            failures.push(name.to_string());
        }
    }
    let status = if failed == 0 { "PASS" } else { "FAIL" };
    let mut s = format!("{status}: {passed} passed, {failed} failed, {ignored} ignored");
    if !failures.is_empty() {
        s += &format!(" (failing: {})", failures.join(", "));
    }
    s
}

fn main() {
    let unit = "running 3 tests\ntest parse::ok ... ok\ntest parse::empty ... FAILED\ntest slow ... ignored\n\ntest result: FAILED. 1 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out";
    let integration = "running 2 tests\ntest cli_help ... ok\ntest cli_version ... ok\n\ntest result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out";
    println!("{}", summarise(unit));
    println!("{}", summarise(&format!("{unit}\n{integration}")));
}