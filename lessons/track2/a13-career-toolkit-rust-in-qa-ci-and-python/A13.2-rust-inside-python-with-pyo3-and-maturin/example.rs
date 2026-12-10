// Cargo.toml
// [lib]
// name = "flaky_tools"
// crate-type = ["cdylib"]
//
// [dependencies]
// pyo3 = { version = "0.25", features = ["extension-module"] }

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

/// The real logic: plain Rust, tested with cargo test.
pub fn failure_rate(results: &[bool]) -> Result<f64, String> {
    if results.is_empty() {
        return Err(String::from("no results"));
    }
    let failed = results.iter().filter(|&&passed| !passed).count();
    Ok(failed as f64 / results.len() as f64)
}

/// The thin wrapper Python sees: flaky_tools.failure_rate([True, False, True]).
#[pyfunction]
#[pyo3(name = "failure_rate")]
fn py_failure_rate(results: Vec<bool>) -> PyResult<f64> {
    failure_rate(&results).map_err(PyValueError::new_err)
}

#[pymodule]
fn flaky_tools(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(py_failure_rate, m)?)?;
    Ok(())
}

// In a virtual environment:
//   pip install maturin
//   maturin develop --release
//   python -c "import flaky_tools; print(flaky_tools.failure_rate([True, False, True, True]))"
//   0.25