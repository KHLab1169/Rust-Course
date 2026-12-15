use std::collections::HashMap;

fn tally(results: &[(&str, &str, bool)]) -> HashMap<(String, String), (u32, u32)> {
    todo!()
}

fn failing(results: &[(&str, &str, bool)]) -> Vec<((String, String), (u32, u32))> {
    todo!()
}

fn main() {
    let r = [("login", "ios", true), ("login", "android", false), ("login", "ios", true), ("pay", "web", false)];
    for ((suite, platform), (p, f)) in failing(&r) {
        println!("{suite} on {platform}: {p} passed, {f} failed");
    }
}
