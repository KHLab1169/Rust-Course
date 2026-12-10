// src/lib.rs
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

mod core; // edit_distance and closest from the previous exercise, unchanged

#[pyfunction]
fn edit_distance(a: &str, b: &str) -> usize {
    core::edit_distance(a, b)
}

#[pyfunction]
fn closest(name: &str, candidates: Vec<String>) -> PyResult<String> {
    let refs: Vec<&str> = candidates.iter().map(String::as_str).collect();
    core::closest(name, &refs)
        .map(String::from)
        .ok_or_else(|| PyValueError::new_err("candidates must not be empty"))
}

#[pymodule]
fn testnames(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(edit_distance, m)?)?;
    m.add_function(wrap_pyfunction!(closest, m)?)?;
    Ok(())
}

# tests/test_testnames.py
import pytest
import testnames

def test_distance():
    assert testnames.edit_distance("kitten", "sitting") == 3

def test_closest():
    assert testnames.closest("test_login", ["test_logout", "test_signup"]) == "test_logout"

def test_closest_needs_candidates():
    with pytest.raises(ValueError, match="must not be empty"):
        testnames.closest("x", [])