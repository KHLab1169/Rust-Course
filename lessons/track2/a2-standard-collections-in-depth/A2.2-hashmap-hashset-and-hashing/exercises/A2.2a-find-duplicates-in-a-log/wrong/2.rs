use std::collections::HashSet;

fn duplicates(ids: &[&str]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut dups = HashSet::new();
    for &id in ids {
        if !seen.insert(id.to_lowercase()) {
            dups.insert(id);
        }
    }
    let mut out: Vec<String> = dups.into_iter().map(String::from).collect();
    out.sort();
    out
}

fn main() {
    println!("{:?}", duplicates(&["r1", "r2", "r1", "r3", "r2", "r1"]));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds() {
        assert_eq!(duplicates(&["a", "b", "a", "a"]), vec!["a"]);
        assert!(duplicates(&["x", "y"]).is_empty());
    }
}
