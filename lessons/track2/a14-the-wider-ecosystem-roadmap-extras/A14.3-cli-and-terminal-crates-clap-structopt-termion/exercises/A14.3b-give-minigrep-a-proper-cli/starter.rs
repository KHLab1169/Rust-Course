/// In your project, add #[derive(ValueEnum)] from clap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Color {
    Auto,
    Always,
    Never,
}

pub fn use_color(choice: Color, is_terminal: bool) -> bool {
    todo!()
}

pub fn highlight(line: &str, query: &str, color: bool) -> String {
    todo!()
}

fn main() {
    use std::io::IsTerminal;
    let color = use_color(Color::Auto, std::io::stdout().is_terminal());
    println!("{}", highlight("to be or not to be", "to", color));
}
