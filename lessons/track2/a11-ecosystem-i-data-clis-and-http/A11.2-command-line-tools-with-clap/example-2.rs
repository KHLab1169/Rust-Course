use clap::{CommandFactory, Parser};

/// Resize images in bulk.
#[derive(Parser)]
#[command(name = "shrink", version = "1.2.0", about, color = clap::ColorChoice::Never)]
#[allow(dead_code)]
struct Cli {
    /// Images to process
    #[arg(required = true)]
    files: Vec<std::path::PathBuf>,
    /// Longest side in pixels
    #[arg(short, long, default_value_t = 1600)]
    max: u32,
    /// JPEG quality (1-100)
    #[arg(short, long, default_value_t = 85, value_parser = clap::value_parser!(u8).range(1..=100))]
    quality: u8,
    /// Overwrite the originals
    #[arg(long)]
    in_place: bool,
}

fn main() {
    println!("{}", Cli::command().render_help());
}