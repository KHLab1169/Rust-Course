fn longest_name(names: Vec<String>) -> &str {
    let mut best = names[0];
    for n in names {
        if n.len() > best.len() {
            best = n;
        }
    }
    &best
}

fn main() {}