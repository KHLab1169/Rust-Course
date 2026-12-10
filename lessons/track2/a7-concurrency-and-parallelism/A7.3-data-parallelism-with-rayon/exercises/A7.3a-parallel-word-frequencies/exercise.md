# Parallel word frequencies

Count word frequencies across many documents in parallel with rayon, using fold to build one HashMap per thread and reduce to merge them.

## Hints

- docs.par_iter().fold(HashMap::new, |mut m, doc| { ...; m })
- .reduce(HashMap::new, |mut a, b| { merge b into a; a })
- Compare the result with a sequential version in a test.

## Explanation

Each thread fills its own map with no locking, and the maps are merged at the end. This map-reduce shape scales far better than sharing one Mutex<HashMap>.

## Checklist

- Count word frequencies across many documents in parallel with rayon, using fold to build one HashMap per thread and reduce to merge them
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
