use std::time::Instant;

fn search_loop<'a>(q: &str, c: &'a str) -> Vec<&'a str> {
    let mut out = Vec::new();
    for line in c.lines() {
        if line.contains(q) {
            out.push(line);
        }
    }
    out
}

fn search_iter<'a>(q: &str, c: &'a str) -> Vec<&'a str> {
    c.lines().filter(|l| l.contains(q)).take(1).collect()
}

fn main() {
    let big = "the quick brown fox\njumps over the lazy dog\n".repeat(100_000);
    let t = Instant::now();
    let a = search_loop("lazy", &big).len();
    println!("loop: {a} matches in {:?}", t.elapsed());
    let t = Instant::now();
    let b = search_iter("lazy", &big).len();
    println!("iter: {b} matches in {:?}", t.elapsed());
}
