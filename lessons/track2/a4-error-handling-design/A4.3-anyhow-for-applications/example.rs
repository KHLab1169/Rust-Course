use anyhow::{bail, Context, Result};
use std::fs;

fn read_threshold(path: &str) -> Result<u32> {
    let text = fs::read_to_string(path)
        .with_context(|| format!("reading threshold file {path}"))?;
    let n: u32 = text.trim().parse().context("threshold must be a whole number")?;
    if n > 100 {
        bail!("threshold {n} is above 100");
    }
    Ok(n)
}

fn main() -> Result<()> {
    fs::write("threshold.txt", "abc")?;
    if let Err(e) = read_threshold("threshold.txt") {
        println!("{e:#}");      // the whole chain on one line
    }
    fs::write("threshold.txt", "250")?;
    println!("{}", read_threshold("threshold.txt").unwrap_err());
    fs::remove_file("threshold.txt")?;
    Ok(())
}