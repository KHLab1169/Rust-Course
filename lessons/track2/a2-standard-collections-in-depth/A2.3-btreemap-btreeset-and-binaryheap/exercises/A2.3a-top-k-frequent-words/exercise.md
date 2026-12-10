# Top K frequent words

Return the k most frequent words in a text using a HashMap for counts and a BinaryHeap. Break ties alphabetically.

## Hints

- Count words into a HashMap<&str, usize>.
- Push (count, Reverse(word)) so higher counts and earlier words come first.
- Pop k times from the heap.

## Explanation

Tuples compare field by field, so (count, Reverse(word)) sorts by count first and then alphabetically. This pattern solves countless ranking problems.

## Checklist

- Return the k most frequent words in a text using a HashMap for counts and a BinaryHeap
- Break ties alphabetically
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
