# Parallel word frequencies

Count word frequencies across many documents in parallel with rayon, using fold to build one HashMap per thread and reduce to merge them.

Write the two steps here first, where they can be checked without rayon. Then, in your own project, write word_freq(docs: &[String]) with par_iter, fold and reduce, and have it use them.

Specification:
- type Counts = HashMap<String, usize> is written for you.
- fn add_doc(counts: Counts, doc: &str) -> Counts is the fold step: it adds the words of one document to counts and returns it. Words are separated by whitespace, and "Rust" and "rust" are the same word, kept in lower case.
- fn merge(a: Counts, b: Counts) -> Counts is the reduce step: it returns the counts of both maps added together.

Examples:
- add_doc(Counts::new(), "a b A") gives a: 2, b: 1.
- Merging {a: 2, b: 1} with {b: 3} gives a: 2, b: 4.

Edge cases: an empty document adds nothing. Merging with an empty map changes nothing, whichever side it is on.

## Hints

- *counts.entry(word.to_lowercase()).or_insert(0) += 1; adds one to a word's count.
- merge does the same with the counts of b: add n instead of 1.
- In your project: docs.par_iter().fold(Counts::new, |counts, doc| add_doc(counts, doc)).reduce(Counts::new, merge)
- Compare the result with a sequential version in a test.

## Explanation

Each thread fills its own map with no locking, and the maps are merged at the end. This map-reduce shape scales far better than sharing one Mutex<HashMap>.

## Checklist

- Count word frequencies across many documents in parallel with rayon, using fold to build one HashMap per thread and reduce to merge them
- A test checks that the parallel counts equal the sequential ones
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
