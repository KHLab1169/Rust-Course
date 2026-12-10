use clap::{Parser, ValueEnum};
use std::path::PathBuf;

#[derive(ValueEnum, Clone, Debug, PartialEq)]
enum Format { Text, Json }

/// Show statistics about text files
#[derive(Parser, Debug)]
#[command(name = "fstat", version)]
struct Cli {
    /// Files to inspect
    #[arg(required = true)]
    paths: Vec<PathBuf>,
    /// Output format
    #[arg(long, value_enum, default_value_t = Format::Text)]
    format: Format,
    /// Show the N longest lines
    #[arg(long, default_value_t = 0)]
    top: usize,
}

fn main() {
    let cli = Cli::parse();
    for p in &cli.paths {
        let text = std::fs::read_to_string(p).unwrap_or_default();
        let mut lines: Vec<&str> = text.lines().collect();
        lines.sort_by_key(|l| std::cmp::Reverse(l.len()));
        match cli.format {
            Format::Text => println!("{}: {} lines", p.display(), text.lines().count()),
            Format::Json => println!("{{\"path\":{:?},\"lines\":{}}}", p.display().to_string(), text.lines().count()),
        }
        for l in lines.iter().take(cli.top) {
            println!("  {l}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses() {
        let c = Cli::try_parse_from(["fstat", "a.txt", "b.txt", "--format", "json", "--top", "3"]).unwrap();
        assert_eq!(c.paths.len(), 2);
        assert_eq!(c.format, Format::Json);
        assert_eq!(c.top, 3);
    }
    #[test]
    fn needs_a_path() {
        assert!(Cli::try_parse_from(["fstat"]).is_err());
    }
    #[test]
    fn rejects_bad_format() {
        assert!(Cli::try_parse_from(["fstat", "a", "--format", "xml"]).is_err());
    }
}