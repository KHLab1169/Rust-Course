use std::collections::HashMap;

fn tally(results: &[(&str, &str, bool)]) -> HashMap<(String, String), (u32, u32)> {
    let mut m: HashMap<(String, String), (u32, u32)> = HashMap::new();
    for &(suite, platform, passed) in results {
        let e = m.entry((suite.to_string(), platform.to_string())).or_insert((0, 0));
        if passed {
            e.1 += 1
        } else {
            e.0 += 1
        }
    }
    m
}

fn failing(results: &[(&str, &str, bool)]) -> Vec<((String, String), (u32, u32))> {
    let mut out: Vec<_> = tally(results).into_iter().filter(|(_, (_, f))| *f > 0).collect();
    out.sort();
    out
}

fn main() {
    let r = [("login", "ios", true), ("login", "android", false), ("login", "ios", true), ("pay", "web", false)];
    for ((suite, platform), (p, f)) in failing(&r) {
        println!("{suite} on {platform}: {p} passed, {f} failed");
    }
}
