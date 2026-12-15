# Top K frequent words

Return the k most frequent words in a text, using a HashMap for the counts and a BinaryHeap to rank them. Break ties alphabetically.

Specification:
- fn top_k(text: &str, k: usize) -> Vec<(String, usize)> returns up to k (word, count) pairs, most frequent first.
- Words are separated by whitespace and compared exactly.
- Words with the same count come in alphabetical order.

Examples:
- top_k("b a c a b a d", 2) is [("a", 3), ("b", 2)].
- top_k("x y z y x", 2) is [("x", 2), ("y", 2)]: x and y tie, and x comes first.

Edge cases: when k is larger than the number of different words, all of them are returned. top_k(text, 0) is empty.

## Hints

- Count words into a HashMap<&str, usize>.
- Push (count, Reverse(word)) so higher counts and earlier words come first.
- Pop up to k times from the heap.

## Explanation

Tuples compare field by field, so (count, Reverse(word)) sorts by count first and then alphabetically. This pattern solves countless ranking problems.
