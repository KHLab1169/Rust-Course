struct Point { x: i32, y: i32 }

enum Message {
    Hello { id: i32 },
    Move { x: i32, y: i32 },
    Color(u8, u8, u8),
}

fn classify(n: i32) -> &'static str {
    match n {
        i32::MIN..=-1 => "negative",
        0 => "zero",
        1 | 2 | 3 => "small",
        x if x % 2 == 0 => "even and big",
        _ => "odd and big",
    }
}

fn main() {
    let p = Point { x: 0, y: 7 };
    match p {
        Point { x: 0, y } => println!("on the y axis at {y}"),
        Point { x, y: 0 } => println!("on the x axis at {x}"),
        Point { x, y } => println!("at ({x}, {y})"),
    }

    for msg in [Message::Hello { id: 5 }, Message::Hello { id: 42 }, Message::Move { x: 1, y: 2 }, Message::Color(0, 160, 255)] {
        match msg {
            Message::Hello { id: id_var @ 3..=7 } => println!("id in range: {id_var}"),
            Message::Hello { id } => println!("other id: {id}"),
            Message::Move { x, .. } => println!("move to x = {x}"),
            Message::Color(r, _, b) => println!("red {r}, blue {b}"),
        }
    }

    let numbers = (2, 4, 8, 16, 32);
    let (first, .., last) = numbers;
    println!("{first} {last} {} {} {}", classify(-5), classify(2), classify(10));
}