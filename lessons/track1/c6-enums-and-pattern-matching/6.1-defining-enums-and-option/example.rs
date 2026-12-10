#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(u8, u8, u8),
}

impl Message {
    fn describe(&self) -> String {
        format!("{self:?}")
    }
}

fn main() {
    let msgs = [
        Message::Write(String::from("hi")),
        Message::Move { x: 1, y: 2 },
        Message::ChangeColor(0, 128, 255),
        Message::Quit,
    ];
    for m in &msgs {
        println!("{}", m.describe());
    }
    let some_number: Option<i32> = Some(5);
    let absent: Option<i32> = None;
    println!("{some_number:?} {absent:?}");
}