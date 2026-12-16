/// In your project, add #[derive(ValueEnum)] from clap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Color {
    Auto,
    Always,
    Never,
}

pub fn use_color(choice: Color, is_terminal: bool) -> bool {
    match choice {
        Color::Always => true,
        Color::Never => false,
        Color::Auto => is_terminal,
    }
}

pub fn highlight(line: &str, query: &str, color: bool) -> String {
    if !color || query.is_empty() {
        return line.to_string();
    }
    line.replacen(query, &format!("\x1b[31m{query}\x1b[0m"), 1)
}

/* The rest of your project, with clap (derive). Color there also derives ValueEnum:

use clap::{Parser, ValueEnum};
use std::io::IsTerminal;
use std::process::ExitCode;

#[derive(Parser)]
#[command(version, about = "Search files for a pattern")]
struct Args {
    /// The text to look for
    query: String,
    /// The files to search
    #[arg(required = true)]
    paths: Vec<std::path::PathBuf>,
    /// Treat upper and lower case as the same
    #[arg(short, long)]
    ignore_case: bool,
    /// When to colour the matches
    #[arg(long, value_enum, default_value_t = Color::Auto)]
    color: Color,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let color = use_color(args.color, std::io::stdout().is_terminal());
    let mut code = ExitCode::SUCCESS;
    for path in &args.paths {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) => {
                eprintln!("minigrep: {}: {e}", path.display());
                code = ExitCode::FAILURE;
                continue;
            }
        };
        for line in text.lines() {
            let found = if args.ignore_case {
                line.to_lowercase().contains(&args.query.to_lowercase())
            } else {
                line.contains(&args.query)
            };
            if found {
                println!("{}", highlight(line, &args.query, color)); // colours exact matches only
            }
        }
    }
    code
}

// tests/cli.rs (cargo add --dev assert_cmd)
// #[test]
// fn piped_output_has_no_colour() {
//     let out = assert_cmd::Command::cargo_bin("minigrep").unwrap()
//         .args(["to", "poem.txt"]).output().unwrap();
//     let text = String::from_utf8(out.stdout).unwrap();
//     assert!(!text.is_empty() && !text.contains('\x1b'));
// }
*/

fn main() {
    use std::io::IsTerminal;
    let color = use_color(Color::Auto, std::io::stdout().is_terminal());
    println!("{}", highlight("to be or not to be", "to", color));
}
