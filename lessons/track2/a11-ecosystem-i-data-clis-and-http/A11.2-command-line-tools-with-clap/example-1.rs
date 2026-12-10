use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

/// A tiny todo manager.
#[derive(Parser, Debug)]
#[command(name = "todo", version = "0.3.0", about, color = clap::ColorChoice::Never)]
struct Cli {
    /// Where todos are stored
    #[arg(long, env = "TODO_FILE", default_value = "todo.json")]
    file: PathBuf,
    /// Print more detail
    #[arg(short, long)]
    verbose: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Add a task
    Add {
        text: Vec<String>,
        #[arg(short, long, value_enum, default_value_t = Priority::Normal)]
        priority: Priority,
    },
    /// List tasks
    List {
        #[arg(long)]
        done: bool,
    },
    /// Mark a task as done
    Done {
        #[arg(value_parser = clap::value_parser!(u32).range(1..))]
        id: u32,
    },
}

#[derive(ValueEnum, Clone, Copy, Debug)]
enum Priority { Low, Normal, Urgent }

fn main() {
    let lines: [&[&str]; 6] = [
        &["todo", "add", "buy", "oat", "milk", "-p", "urgent"],
        &["todo", "--file", "work.json", "-v", "list", "--done"],
        &["todo", "done", "0"],
        &["todo", "add", "x", "--priority", "someday"],
        &["todo", "lsit"],
        &["todo", "--version"],
    ];
    for args in lines {
        println!("$ {}", args.join(" "));
        match Cli::try_parse_from(args) {
            Ok(cli) => println!("{:?} (file {:?}, verbose {})\n", cli.command, cli.file, cli.verbose),
            Err(e) => {
                let text = e.render().to_string();
                let useful: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with("Usage") && !l.starts_with("For more")).collect();
                println!("{}\n", useful.join("\n"));
            }
        }
    }
}