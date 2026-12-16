pub fn by_match(s: &str) -> usize {
    s.bytes().filter(|b| !matches!(b, b'a' | b'e' | b'i' | b'o' | b'u')).count()
}

pub fn by_contains(s: &str) -> usize {
    s.chars().filter(|c| "aeiou".contains(*c)).count()
}

/* The rest of your project, where the two functions are in src/lib.rs of a crate called vowels:

# Cargo.toml
[dev-dependencies]
criterion = "0.5"

[[bench]]
name = "vowels"
harness = false

// benches/vowels.rs
use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;
use vowels::{by_contains, by_match};

fn bench(c: &mut Criterion) {
    let text = "the quick brown fox jumps over the lazy dog ".repeat(230);
    c.bench_function("match bytes", |b| b.iter(|| by_match(black_box(&text))));
    c.bench_function("contains chars", |b| b.iter(|| by_contains(black_box(&text))));
}

criterion_group!(benches, bench);
criterion_main!(benches);

// $ cargo bench
// match bytes      time: [about 5 µs ...]
// contains chars   time: [about 7 µs ...]
*/

fn main() {
    let text = "the quick brown fox";
    println!("{} {}", by_match(text), by_contains(text));
}
