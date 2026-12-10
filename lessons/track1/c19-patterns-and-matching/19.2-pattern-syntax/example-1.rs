enum Color {
    Rgb(u8, u8, u8),
    Hsv(u16, u8, u8),
}

enum Message {
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(Color),
    Quit,
}

struct Point3 {
    x: i32,
    y: i32,
    z: i32,
}

fn classify(n: i32, lucky: i32) -> String {
    match n {
        0 => "zero".into(),
        1 | 2 | 3 => "small".into(),
        x if x == lucky => format!("{x} is the lucky number"),     // guard compares with an outer value
        id @ 4..=9 => format!("single digit {id}"),
        n if n < 0 => "negative".into(),
        _ => "big".into(),
    }
}

fn describe(msg: &Message) -> String {
    match msg {
        Message::Move { x: 0, y } => format!("vertical move by {y}"),
        Message::Move { x, y: 0 } => format!("horizontal move by {x}"),
        Message::Move { x, y } => format!("diagonal to ({x}, {y})"),
        Message::Write(text) if text.is_empty() => "empty note".into(),
        Message::Write(text) => format!("note: {text}"),
        Message::ChangeColor(Color::Rgb(r, _, b)) => format!("rgb, red {r} blue {b}"),
        Message::ChangeColor(Color::Hsv(h, ..)) => format!("hsv, hue {h}"),
        Message::Quit => "quit".into(),
    }
}

fn main() {
    println!("{:?}", [0, 2, 13, 7, -5, 42].map(|n| classify(n, 13)));
    let inbox = [
        Message::Move { x: 0, y: 5 }, Message::Move { x: -3, y: 0 }, Message::Move { x: 1, y: 1 },
        Message::Write(String::new()), Message::Write("hi".into()),
        Message::ChangeColor(Color::Rgb(255, 0, 64)), Message::ChangeColor(Color::Hsv(210, 50, 80)), Message::Quit,
    ];
    for m in &inbox {
        println!("{}", describe(m));
    }
    let p = Point3 { x: 1, y: 2, z: 3 };
    let Point3 { x, .. } = p;
    let (first, .., last) = (10, 20, 30, 40);
    println!("x = {x}, z unused = {}, first {first}, last {last}", p.z + p.y - p.y);
}