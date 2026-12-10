# The Rust core behind a Python extension

Write the pure-Rust function you will expose to Python with PyO3: an edit distance used to match flaky test names across renames.

Specification:
- edit_distance(a: &str, b: &str) -> usize returns the Levenshtein distance: the fewest single-character insertions, deletions or substitutions that turn a into b.
- Work on characters, not bytes, so accented names count correctly.
- closest<'a>(name: &str, candidates: &[&'a str]) -> Option<&'a str> returns the candidate with the smallest distance (first on ties), or None for an empty list.
- Keep this code free of PyO3: the #[pyfunction] wrapper in the next exercise just calls it.

Examples:
- edit_distance("kitten", "sitting") returns 3
- closest("test_login", &["test_logout", "test_login_ok", "test_signup"]) returns Some("test_logout")

Edge cases: edit_distance("", "abc") is 3; edit_distance("café", "cafe") is 1.

## Hints

- Keep one row of the distance table: row j holds the distance between the first i characters of a and the first j of b.
- Each cell is the minimum of substitute (diagonal + cost), delete (above + 1) and insert (left + 1).
- min_by_key returns the first minimum, which gives the tie rule for free.

## Explanation

Keeping the core in plain Rust means cargo test covers it without Python, and the PyO3 layer stays a thin adapter. Edit distance is a good fit for Rust: it's a tight double loop that Python runs slowly on large test suites.
