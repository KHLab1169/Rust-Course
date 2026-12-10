use std::time::Instant;

fn count_loop(text: &str, query: &str) -> usize {
    let mut n = 0;
    for line in text.lines() {
        if line.contains(query) {
            n += 1;
        }
    }
    n
}

fn count_iter(text: &str, query: &str) -> usize {
    text.lines().filter(|l| l.contains(query)).count()
}

fn main() {
    let text = "the quick brown fox\njumps over\nthe lazy dog\n".repeat(50_000);
    let start = Instant::now();
    let a = count_loop(&text, "the");
    let t_loop = start.elapsed();
    let start = Instant::now();
    let b = count_iter(&text, "the");
    let t_iter = start.elapsed();
    println!("same answer: {} ({a} lines)", a == b);
    println!("iterator within 2x of the loop: {}", t_iter.as_secs_f64() < 2.0 * t_loop.as_secs_f64() + 0.001);
}