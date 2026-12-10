enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Say(String),
    Color(u8, u8, u8),
}

fn describe(command: &Command) -> String {
    todo!()
}
