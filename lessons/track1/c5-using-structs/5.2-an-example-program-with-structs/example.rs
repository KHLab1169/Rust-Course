#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn area(rect: &Rectangle) -> u32 {
    rect.width * rect.height
}

fn main() {
    let scale = 2;
    let rect = Rectangle {
        width: dbg!(30 * scale), // prints the file, line and value
        height: 50,
    };
    dbg!(&rect);
    println!("area = {}", area(&rect));
}