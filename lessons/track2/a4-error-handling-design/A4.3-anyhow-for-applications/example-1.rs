use anyhow::{bail, ensure, Context, Result};
use std::fs;

#[derive(Debug)]
struct Settings {
    workers: u32,
    output: String,
}

fn parse_settings(text: &str) -> Result<Settings> {
    let mut workers = None;
    let mut output = None;
    for (n, line) in text.lines().enumerate() {
        let (key, value) = line.split_once('=').with_context(|| format!("line {}: expected key=value", n + 1))?;
        match key.trim() {
            "workers" => workers = Some(value.trim().parse::<u32>().with_context(|| format!("line {}: workers must be a number", n + 1))?),
            "output" => output = Some(value.trim().to_string()),
            other => bail!("line {}: unknown setting {other:?}", n + 1),
        }
    }
    let workers = workers.context("workers is required")?;
    ensure!((1..=64).contains(&workers), "workers must be between 1 and 64, got {workers}");
    Ok(Settings { workers, output: output.unwrap_or_else(|| "out".into()) })
}

fn load(path: &str) -> Result<Settings> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {path}"))?;
    parse_settings(&text).with_context(|| format!("invalid settings in {path}"))
}

fn main() {
    let files = [("ok.ini", "workers=4\noutput=report"), ("typo.ini", "workers=four"), ("range.ini", "workers=500"),
                 ("unknown.ini", "workers=2\ncolour=blue"), ("blank.ini", "output=x")];
    for (name, text) in files {
        fs::write(name, text).unwrap();
    }
    for path in ["ok.ini", "typo.ini", "range.ini", "unknown.ini", "blank.ini", "missing.ini"] {
        match load(path) {
            Ok(s) => println!("{path}: {s:?}"),
            Err(e) => {
                let io = e.root_cause().downcast_ref::<std::io::Error>().is_some();
                println!("{path}: {e:#}{}", if io { "  [an I/O problem]" } else { "" });
            }
        }
    }
}