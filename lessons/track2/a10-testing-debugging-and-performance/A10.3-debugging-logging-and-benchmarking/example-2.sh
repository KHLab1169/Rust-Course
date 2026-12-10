$ cat benches/encode.rs
use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;
fn bench(c: &mut Criterion) {
    let text = "aaabbbcccc".repeat(1000);
    c.bench_function("encode 10k chars", |b| b.iter(|| rle::encode(black_box(&text))));
}
criterion_group!(benches, bench);
criterion_main!(benches);

$ cargo bench
encode 10k chars        time:   [41.212 µs 41.388 µs 41.590 µs]
                        change: [-38.471% -37.902% -37.311%] (p = 0.00 < 0.05)
                        Performance has improved.

$ cargo install flamegraph && cargo flamegraph --bin rle -- big-input.txt
Wrote flamegraph.svg (open it in a browser; wide bars are where time goes)