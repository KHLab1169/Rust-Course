# Examples for A13.2

## Worked example: A PyO3 module around a plain Rust function

PyO3 converts arguments and return values for you: a Python list of bools arrives as Vec<bool>, and a Rust Err becomes a ValueError in Python. maturin builds the extension and installs it into the active virtual environment; maturin build --release makes a wheel you can publish. Check PyO3's guide for the current version number before you start, since its API moves quickly.

## Example 1: Keep the core free of PyO3

The PyO3 wrapper for this would take `&str` and return a `BTreeMap<String, u32>`, which PyO3 turns into a Python dict. Returning `&str` keys borrowed from the input works in Rust but not across the boundary, so the wrapper converts them to owned Strings.

## Example 2: Errors that make sense on both sides

With a Display implementation, the wrapper can raise `PyValueError::new_err(e.to_string())` and Python users see the same clear message Rust users do. A typed error enum keeps the Rust side testable: tests can match on `ParseError::BadLine { number: 2, .. }` instead of comparing strings.
