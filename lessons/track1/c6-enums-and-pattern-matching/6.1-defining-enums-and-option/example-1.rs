#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(u8, u8, u8),
}

impl Message {
    fn describe(&self) -> String {
        match self {
            Message::Quit => "quit".to_string(),
            Message::Move { x, y } => format!("move to ({x}, {y})"),
            Message::Write(text) => format!("write {text:?}"),
            Message::ChangeColor(r, g, b) => format!("colour #{r:02x}{g:02x}{b:02x}"),
        }
    }
}

fn find_user(id: u32) -> Option<&'static str> {
    match id {
        1 => Some("Ada"),
        2 => Some("Ben"),
        _ => None,
    }
}

fn main() {
    let inbox = [Message::Write(String::from("hi")), Message::Move { x: 3, y: -1 }, Message::ChangeColor(0, 128, 255), Message::Quit];
    for m in &inbox {
        println!("{}", m.describe());
    }
    for id in [1, 7] {
        let name = find_user(id).unwrap_or("unknown");
        println!("user {id}: {name} (raw: {:?})", find_user(id));
    }
}