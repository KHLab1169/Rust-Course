#[derive(Debug, PartialEq)]
pub struct Stats<'a> {
    pub lines: usize,
    pub longest: Vec<&'a str>,
}

pub fn stats(text: &str, top: usize) -> Stats<'_> {
    let mut longest: Vec<&str> = text.lines().collect();
    let lines = longest.len();
    longest.sort_by_key(|l| l.chars().count());
    longest.reverse();
    longest.truncate(top);
    Stats { lines, longest }
}

/* The rest of your project, with clap (derive) and serde_json:

use clap::{Parser, ValueEnum};
use std::path::PathBuf;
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

fn json_line(path: &str, s: &Stats) -> String {
    serde_json::json!({ "path": path, "lines": s.lines, "longest": s.longest }).to_string()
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
        let s = stats(&text, cli.top);
        let path = p.display().to_string();
        match cli.format {
            Format::Text => {
                println!("{path}: {} lines", s.lines);
                for l in &s.longest {
                    println!("  {l}");
                }
            }
            // One JSON object per line, so the output stays valid with several files
            Format::Json => println!("{}", json_line(&path, &s)),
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
        let s = stats("bb\na\ncccc\n", 2);
        assert_eq!((s.lines, s.longest), (3, vec!["cccc", "bb"]));
    }
    #[test]
    fn json_includes_the_longest_lines() {
        let s = stats("say \"hi\"\n", 1);
        assert_eq!(json_line("a.txt", &s), r#"{"lines":1,"longest":["say \"hi\""],"path":"a.txt"}"#);
    }
}
*/

fn main() {
    println!("{:?}", stats("one\nthree\nsix or so\n", 2));
}
