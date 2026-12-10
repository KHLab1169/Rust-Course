enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Say(String),
    Color(u8, u8, u8),
}

fn describe(command: &Command) -> String {
    match command {
        Command::Quit => String::from("quit"),
        Command::Move { x, y } => format!("move to ({y}, {x})"),
        Command::Say(text) => format!("say: {text}"),
        Command::Color(r, g, b) => format!("color #{r:02X}{g:02X}{b:02X}"),
    }
}
