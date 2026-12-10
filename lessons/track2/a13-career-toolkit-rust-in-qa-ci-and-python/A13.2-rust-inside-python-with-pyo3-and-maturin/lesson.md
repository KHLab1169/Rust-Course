# Rust inside Python with PyO3 and maturin

Speed up a slow Python helper by writing it in Rust: keep the logic in plain Rust, expose it with PyO3's #[pyfunction] and #[pymodule], build and install it with maturin, convert errors to Python exceptions, and test it from both cargo test and pytest.

## Idea

Python is the language of most test automation, and Rust can make its slowest parts fast without asking anyone to leave Python. **PyO3** is the crate that connects the two: it converts Python values to Rust types and back, turns a Rust `Err` into a Python exception, and lets you mark functions with **`#[pyfunction]`** and group them in a **`#[pymodule]`**. **maturin** builds the result into a Python extension: `maturin develop` installs it into your virtual environment, and `maturin build --release` makes a wheel you can publish to PyPI.

The design rule that keeps this maintainable is a **thin wrapper**: put the real logic in ordinary Rust functions that know nothing about Python, test them with `cargo test`, and make each `#[pyfunction]` a few lines that convert types and errors. Then pytest only needs to check the boundary: names, argument types and exceptions.

Pick the right work to move. Rust pays off for CPU-heavy loops (parsing large logs, comparing thousands of names, hashing files) where Python spends its time in the interpreter. It doesn't help code that mostly waits on a browser, a network or a database.

## How

- Start with `maturin new --bindings pyo3 NAME`; `crate-type = ["cdylib"]` in Cargo.toml.
- `#[pyfunction] fn f(x: Vec<bool>) -> PyResult<f64>`; register with `m.add_function(wrap_pyfunction!(f, m)?)?`.
- Errors: `.map_err(PyValueError::new_err)` turns a `String` error into a `ValueError`.
- Build: `maturin develop --release`; test with `cargo test` and `pytest`.
- Measure before and after with the same input, in release builds.

## Common mistakes

**Putting logic inside `#[pyfunction]`.** It can only be tested through Python; keep the wrapper thin.

**Measuring a debug build.** `maturin develop` without `--release` can be slower than Python.

**Moving I/O-bound code to Rust.** Waiting on a browser or network doesn't get faster.

**Panicking across the boundary.** Return `PyResult` so Python gets an exception, not a crash report.

## Key points

- PyO3 converts types and errors; maturin builds and installs the extension.
- Keep a plain Rust core and a thin wrapper.
- Test the core with cargo test, the boundary with pytest.
- Move CPU-heavy loops, and measure in release mode.
