use clap::{Parser, ValueEnum};
use std::io::IsTerminal;

#[derive(Clone, Copy, ValueEnum)]
enum Color {
    Auto,
    Always,
    Never,
}

#[derive(Parser)]
#[command(version, about = "Search files for a pattern")]
struct Args {
    query: String,
    #[arg(required = true)]
    paths: Vec<std::path::PathBuf>,
    #[arg(short, long)]
    ignore_case: bool,
    #[arg(long, value_enum, default_value_t = Color::Auto)]
    color: Color,
}

fn use_color(choice: Color) -> bool {
    match choice {
        Color::Always => true,
        Color::Never => false,
        Color::Auto => std::io::stdout().is_terminal(),
    }
}

// tests/cli.rs
// #[test]
// fn piped_output_has_no_colour() {
//     let out = assert_cmd::Command::cargo_bin("minigrep").unwrap()
//         .args(["to", "poem.txt"]).output().unwrap();
//     let text = String::from_utf8(out.stdout).unwrap();
//     assert!(!text.contains('\x1b'));
// }