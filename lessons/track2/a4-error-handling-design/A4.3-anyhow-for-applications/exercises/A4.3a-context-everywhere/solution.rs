use anyhow::{Context, Result};
use std::fs;

fn total_size(manifest: &str) -> Result<u64> {
    let list = fs::read_to_string(manifest).with_context(|| format!("reading manifest {manifest}"))?;
    let mut total = 0;
    for path in list.lines().map(str::trim).filter(|l| !l.is_empty()) {
        total += fs::metadata(path).with_context(|| format!("checking {path}"))?.len();
    }
    Ok(total)
}

fn main() -> Result<()> {
    fs::write("a.txt", "hello")?;
    fs::write("manifest.txt", "a.txt\n")?;
    println!("{} bytes", total_size("manifest.txt")?);
    fs::remove_file("a.txt")?;
    fs::remove_file("manifest.txt")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_missing_file() {
        let dir = std::env::temp_dir();
        let m = dir.join("anyhow_manifest_test.txt");
        std::fs::write(&m, "definitely_missing_file.bin\n").unwrap();
        let err = format!("{:#}", total_size(m.to_str().unwrap()).unwrap_err());
        assert!(err.contains("definitely_missing_file.bin"), "{err}");
    }
}