use std::collections::HashMap;

fn tally(results: &[(&str, &str, bool)]) -> HashMap<(String, String), (u32, u32)> {
    let mut m: HashMap<(String, String), (u32, u32)> = HashMap::new();
    for &(suite, platform, passed) in results {
        let e = m.entry((suite.to_string(), platform.to_string())).or_insert((0, 0));
        if passed { e.0 += 1 } else { e.1 += 1 }
    }
    m
}

fn main() {
    let r = [("login", "ios", true), ("login", "android", false), ("login", "ios", true), ("pay", "web", false)];
    let mut failing: Vec<_> = tally(&r).into_iter().filter(|(_, (_, f))| *f > 0).collect();
    failing.sort();
    for ((suite, platform), (p, f)) in failing {
        println!("{suite} on {platform}: {p} passed, {f} failed");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts() {
        let t = tally(&[("a", "x", true), ("a", "x", false)]);
        assert_eq!(t[&("a".to_string(), "x".to_string())], (1, 1));
    }
}