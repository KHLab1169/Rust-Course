use std::path::{Path, PathBuf};

/// Parse every .xml file in a folder, one result per file, in file-name order. `parse` gets a file's
/// text; in your project it is parse_junit.
pub fn load_runs<T>(path: &Path, parse: impl Fn(&str) -> Result<T, String>) -> Result<Vec<T>, String> {
    todo!()
}
