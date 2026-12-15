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
- A test checks that the parallel counts equal the sequential ones
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
