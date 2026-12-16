use clap::{Parser, ValueEnum};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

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

#[derive(Serialize)]
struct Stats<'a> {
    path: String,
    lines: usize,
    longest: Vec<&'a str>,
}

fn stats<'a>(path: &Path, text: &'a str, top: usize) -> Stats<'a> {
    let mut longest: Vec<&str> = text.lines().collect();
    let lines = longest.len();
    longest.sort_by_key(|l| std::cmp::Reverse(l.chars().count()));
    longest.truncate(top);
    Stats { path: path.display().to_string(), lines, longest }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let mut code = ExitCode::SUCCESS;
    for p in &cli.paths {
        let text = match std::fs::read_to_string(p) {
            Ok(text) => text,
            Err(e) => {
                eprintln!("fstat: {}: {e}", p.display());
                code = ExitCode::FAILURE;
                continue; // still report the other files
            }
        };
        let s = stats(p, &text, cli.top);
        match cli.format {
            Format::Text => {
                println!("{}: {} lines", s.path, s.lines);
                for l in &s.longest {
                    println!("  {l}");
                }
            }
            // One JSON object per line, so the output stays valid with several files
            Format::Json => println!("{}", serde_json::to_string(&s).expect("plain data serialises")),
        }
    }
    code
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
    #[test]
    fn top_keeps_the_longest_lines() {
        let s = stats(Path::new("a.txt"), "bb\na\ncccc\n", 2);
        assert_eq!((s.lines, s.longest), (3, vec!["cccc", "bb"]));
    }
    #[test]
    fn json_includes_the_longest_lines() {
        let s = stats(Path::new("a.txt"), "say \"hi\"\n", 1);
        assert_eq!(serde_json::to_string(&s).unwrap(), r#"{"path":"a.txt","lines":1,"longest":["say \"hi\""]}"#);
    }
}
