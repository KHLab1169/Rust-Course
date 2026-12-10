# Ship your edit distance to Python

Wrap the edit_distance and closest functions from the previous exercise in a PyO3 module named testnames, build it with maturin develop, and write a pytest file that checks both functions from Python, including the error when closest gets an empty list. Then time it against a pure-Python version on 2,000 test names.

## Hints

- Create the project with maturin new --bindings pyo3 testnames.
- closest returns Option in Rust; turn None into a ValueError so Python callers get a clear error.
- Use time.perf_counter() around a loop of calls for a rough comparison, and build with --release.

## Explanation

The wrapper only converts types and errors; everything worth testing stays in core, where cargo test covers it. pytest then checks the boundary: names, argument types and the exception. On thousands of names the Rust version is typically tens of times faster than a pure-Python double loop, a concrete result for a CV bullet if you measure it yourself.

## Checklist

- maturin develop builds the module and Python can import it
- pytest passes, including a test for the ValueError
- cargo test still covers the core functions
- You measured the speed difference on the same input and wrote down the numbers
