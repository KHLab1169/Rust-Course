// src/lib.rs, inside impl KvStore: force what was written so far onto the disk
//     pub fn sync(&self) -> io::Result<()> { self.file.sync_data() }

// benches/engine.rs
use criterion::{criterion_group, criterion_main, BatchSize, Criterion};
use kvlog::KvStore;
use tempfile::TempDir;

fn pairs() -> Vec<(Vec<u8>, Vec<u8>)> {
    (0..10_000).map(|i| (format!("key-{i:012}").into_bytes(), vec![b'x'; 100])).collect()
}

/// An empty store in a fresh folder. The store comes first, so its file closes before the folder goes.
/// On Linux /tmp can be in memory, where syncing costs nothing: run with TMPDIR set to a real disk.
fn fresh_store() -> (KvStore, TempDir) {
    let dir = tempfile::tempdir().unwrap();
    (KvStore::open(&dir.path().join("bench.log")).unwrap(), dir)
}

fn fill(kv: &mut KvStore, data: &[(Vec<u8>, Vec<u8>)], sync: bool) {
    for (k, v) in data {
        kv.set(k, v).unwrap();
        if sync {
            kv.sync().unwrap();
        }
    }
}

fn bench(c: &mut Criterion) {
    let data = pairs();
    let mut group = c.benchmark_group("10k pairs");
    group.sample_size(10); // the synced run is slow: allow several minutes
    for (name, sync) in [("set, no sync", false), ("set, sync every write", true)] {
        group.bench_function(name, |b| {
            b.iter_batched(
                fresh_store,
                |(mut kv, dir)| {
                    fill(&mut kv, &data, sync);
                    (kv, dir) // returned, so deleting the file isn't timed
                },
                BatchSize::PerIteration,
            )
        });
    }
    let (mut kv, _dir) = fresh_store();
    fill(&mut kv, &data, false);
    group.bench_function("get", |b| {
        b.iter(|| {
            for (k, _) in &data {
                assert!(kv.get(k).unwrap().is_some());
            }
        })
    });
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
