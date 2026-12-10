use clap::{Parser, Subcommand, ValueEnum};

/// A tiny todo manager
#[derive(Parser, Debug)]
#[command(version, about)]
struct Cli {
    /// Path to the todo file
    #[arg(short, long, env = "TODO_FILE", default_value = "todo.json")]
    file: String,
    /// Print more details
    #[arg(short, long)]
    verbose: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Add a task
    Add { text: String, #[arg(short, long, value_enum, default_value_t = Priority::Normal)] priority: Priority },
    /// List tasks
    List { #[arg(long)] all: bool },
    /// Mark a task as done
    Done { id: u32 },
}

#[derive(ValueEnum, Clone, Debug)]
enum Priority { Low, Normal, High }

fn main() {
    let cli = Cli::parse();
    match &cli.command {
        Command::Add { text, priority } => println!("add {text:?} ({priority:?}) to {}", cli.file),
        Command::List { all } => println!("list (all: {all})"),
        Command::Done { id } => println!("done #{id}"),
    }
}