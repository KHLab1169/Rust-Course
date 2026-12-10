use criterion::{criterion_group, criterion_main, BatchSize, Criterion};
use kvlog::KvStore;

fn keys() -> Vec<(Vec<u8>, Vec<u8>)> {
    (0..10_000).map(|i| (format!("key-{i:012}").into_bytes(), vec![b'x'; 100])).collect()
}

fn bench(c: &mut Criterion) {
    let data = keys();
    c.bench_function("set 10k", |b| {
        b.iter_batched(
            || {
                let p = tempfile::NamedTempFile::new().unwrap().into_temp_path();
                KvStore::open(&p).unwrap()
            },
            |mut kv| for (k, v) in &data { kv.set(k, v).unwrap(); },
            BatchSize::PerIteration,
        )
    });
    let p = tempfile::NamedTempFile::new().unwrap().into_temp_path();
    let mut kv = KvStore::open(&p).unwrap();
    for (k, v) in &data { kv.set(k, v).unwrap(); }
    c.bench_function("get 10k", |b| b.iter(|| for (k, _) in &data { kv.get(k).unwrap(); }));
}

criterion_group!(benches, bench);
criterion_main!(benches);